use super::*;

/// Detects the syntax highlighting language identifier for `file_path` from its file extension.
///
/// # Arguments
///
/// - `&str` - Relative or absolute file path.
///
/// # Returns
///
/// - `&'static str` - Language identifier recognized by `EuvCodeBlock`.
#[must_use]
pub(crate) fn detect_code_language(file_path: &str) -> &'static str {
    let ext: String = Path::new(file_path)
        .extension()
        .and_then(|val: &OsStr| val.to_str())
        .map(|val: &str| val.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "rs" => LANG_RUST,
        "ts" | "tsx" => LANG_TYPESCRIPT,
        "js" | "jsx" | "mjs" | "cjs" => LANG_JAVASCRIPT,
        "py" => LANG_PYTHON,
        EXT_JSON => LANG_JSON,
        EXT_TOML => LANG_TOML,
        EXT_YAML | "yml" => LANG_YAML,
        "md" | "mdc" => LANG_MARKDOWN,
        EXT_BASH | "sh" | "zsh" => LANG_BASH,
        EXT_HTML | "htm" => LANG_HTML,
        "css" => LANG_CSS,
        "go" => LANG_GO,
        "sql" => LANG_SQL,
        EXT_SWIFT => LANG_SWIFT,
        "kt" | "kts" => LANG_KOTLIN,
        EXT_JAVA => LANG_JAVA,
        "c" | "h" | "cc" | "cpp" | "hpp" => LANG_CPP,
        _ => LANG_TEXT,
    }
}

/// Resolves `rel_path` inside `workspace_root`, accepting relative paths and absolute paths that canonicalize within `workspace_root` while rejecting escapes and `..` traversal.
///
/// # Arguments
///
/// - `&Path` - Canonical workspace root directory.
/// - `&str` - Workspace-relative or in-workspace absolute path string.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Safe resolved path inside `workspace_root` or traversal error.
pub(crate) fn resolve_workspace_path(
    workspace_root: &Path,
    rel_path: &str,
) -> Result<PathBuf, String> {
    if rel_path.contains('\0') {
        return Err(ERR_PATH_OUTSIDE_WORKSPACE.to_string());
    }
    let canon_root: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .map_err(|_: String| ERR_PATH_OUTSIDE_WORKSPACE.to_string())?;
    let trimmed: &str = rel_path.trim().trim_start_matches("./");
    let candidate: PathBuf = if trimmed.is_empty() || trimmed == "." {
        canon_root.clone()
    } else {
        let rel: &Path = Path::new(trimmed);
        if rel.is_absolute() || trimmed.starts_with('~') {
            rel.to_path_buf()
        } else {
            let mut clean: PathBuf = canon_root.clone();
            for comp in rel.components() {
                match comp {
                    Component::Normal(part) => clean.push(part),
                    Component::CurDir => {}
                    Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                        return Err(ERR_PATH_OUTSIDE_WORKSPACE.to_string());
                    }
                }
            }
            clean
        }
    };
    let canon_target: PathBuf = canonicalize_with_leaf(&canon_root, &candidate)
        .map_err(|_: String| ERR_PATH_OUTSIDE_WORKSPACE.to_string())?;
    if !path_starts_with_normalized(&canon_target, &canon_root) {
        return Err(ERR_PATH_OUTSIDE_WORKSPACE.to_string());
    }
    Ok(canon_target)
}

/// Resolves `raw_path` relative to `workspace_root` and validates access against `sandbox`, permitting workspace paths, configured allowed roots, or arbitrary paths when `bypass_sandbox` or unrestricted sandbox mode is active.
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine providing confinement mode and allowed roots.
/// - `&Path` - Workspace root directory.
/// - `&str` - Relative or absolute path string.
/// - `SandboxAccessKind` - Requested filesystem access category.
/// - `bool` - When `true`, performs one-shot escalated resolution without sandbox denial checks.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Canonicalized target path or structured sandbox denial error.
pub(crate) fn resolve_sandboxed_path(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    raw_path: &str,
    access: SandboxAccessKind,
    bypass_sandbox: bool,
) -> Result<PathBuf, String> {
    if raw_path.contains('\0') {
        return Err(format!(
            "sandbox denied ({SB_RULE_NULL_BYTE}): {SB_ERR_NUL_BYTE}"
        ));
    }
    let canon_root: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .map_err(|err: String| format!("sandbox denied ({SB_RULE_INVALID_PATH}): {err}"))?;
    let trimmed: &str = raw_path.trim();
    let canon_target: PathBuf = if trimmed.is_empty() || trimmed == "." {
        canon_root
    } else {
        canonicalize_with_leaf(&canon_root, Path::new(trimmed))
            .map_err(|err: String| format!("sandbox denied ({SB_RULE_INVALID_PATH}): {err}"))?
    };
    if bypass_sandbox || sandbox.policy().is_unrestricted() {
        return Ok(canon_target);
    }
    let decision: SandboxDecision = sandbox.check_path(&canon_target, access);
    if !decision.is_allowed() {
        return Err(format!(
            "sandbox denied ({}): {}",
            decision.get_rule(),
            decision.get_reason()
        ));
    }
    Ok(canon_target)
}

/// Recursively builds a sorted directory tree rooted at an already-validated `start_path`.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory used for relative path labels when `start_path` lies within it.
/// - `&Path` - Canonicalized starting directory path.
/// - `usize` - Maximum recursion depth.
///
/// # Returns
///
/// - `Result<FileTreeNode, String>` - Hierarchical directory tree or filesystem error.
pub(crate) fn list_resolved_directory_tree(
    workspace_root: &Path,
    start_path: &Path,
    max_depth: usize,
) -> Result<FileTreeNode, String> {
    let canon_ws: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .map_err(|_: String| ERR_PATH_OUTSIDE_WORKSPACE.to_string())?;
    if !start_path.exists() {
        return Err(ERR_PATH_NOT_FOUND.to_string());
    }
    let tree_root: &Path = if path_starts_with_normalized(start_path, &canon_ws) {
        &canon_ws
    } else {
        start_path
    };
    let mut visited: usize = 0;
    build_tree_node(tree_root, start_path, 0, max_depth.max(1), &mut visited)
}

/// Recursively builds a sorted workspace directory tree suitable for `EuvTree` rendering.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Optional relative subdirectory path (`""` for workspace root).
/// - `usize` - Maximum recursion depth.
///
/// # Returns
///
/// - `Result<FileTreeNode, String>` - Hierarchical workspace directory tree or error.
#[cfg(test)]
pub(crate) fn list_directory_tree(
    workspace_root: &Path,
    rel_subpath: &str,
    max_depth: usize,
) -> Result<FileTreeNode, String> {
    let canon_root: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .map_err(|_: String| ERR_PATH_OUTSIDE_WORKSPACE.to_string())?;
    let start_path: PathBuf = resolve_workspace_path(&canon_root, rel_subpath)?;
    list_resolved_directory_tree(&canon_root, &start_path, max_depth)
}

/// Recursive helper populating one `FileTreeNode` with bounded entry count and deterministic sorting.
///
/// # Arguments
///
/// - `&Path` - Workspace root used to compute normalized relative paths.
/// - `&Path` - Current filesystem entry path.
/// - `usize` - Current recursion depth.
/// - `usize` - Maximum allowed depth.
/// - `&mut usize` - Shared visited node counter enforcing `MAX_TREE_ENTRIES`.
///
/// # Returns
///
/// - `Result<FileTreeNode, String>` - Constructed node or filesystem error.
fn build_tree_node(
    workspace_root: &Path,
    current: &Path,
    depth: usize,
    max_depth: usize,
    visited: &mut usize,
) -> Result<FileTreeNode, String> {
    *visited = visited.saturating_add(1);
    if !is_path_within_canon_root(workspace_root, current) {
        return Err(ERR_PATH_OUTSIDE_WORKSPACE.to_string());
    }
    let meta: Metadata =
        fs::metadata(current).map_err(|err: io::Error| format!("metadata error: {err}"))?;
    let is_dir: bool = meta.is_dir();
    let name: String = current
        .file_name()
        .and_then(|val: &OsStr| val.to_str())
        .map(|val: &str| val.to_string())
        .unwrap_or_else(|| DEFAULT_WORKSPACE_LABEL.to_string());
    let rel_path: String = current
        .strip_prefix(workspace_root)
        .ok()
        .map(|rel: &Path| rel.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    let mut children: Vec<FileTreeNode> = Vec::new();
    let is_collapsed_ignored: bool = depth > 0 && COLLAPSED_IGNORED_DIRS.contains(&name.as_str());
    if is_dir && !is_collapsed_ignored && depth < max_depth && *visited < MAX_TREE_ENTRIES {
        let mut raw_entries: Vec<(bool, PathBuf)> = Vec::new();
        if let Ok(read_dir) = fs::read_dir(current) {
            for entry in read_dir.flatten() {
                let entry_name: String = entry.file_name().to_string_lossy().to_string();
                if HIDDEN_WORKSPACE_DIRS.contains(&entry_name.as_str()) {
                    continue;
                }
                let entry_path: PathBuf = entry.path();
                if !is_path_within_canon_root(workspace_root, &entry_path) {
                    continue;
                }
                let entry_is_dir: bool = entry
                    .file_type()
                    .map(|ft: fs::FileType| ft.is_dir())
                    .unwrap_or(false);
                raw_entries.push((entry_is_dir, entry_path));
            }
        }
        raw_entries.sort_by(|left: &(bool, PathBuf), right: &(bool, PathBuf)| {
            right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1))
        });
        for (_, child_path) in raw_entries.into_iter() {
            if *visited >= MAX_TREE_ENTRIES {
                break;
            }
            if let Ok(child_node) =
                build_tree_node(workspace_root, &child_path, depth + 1, max_depth, visited)
            {
                children.push(child_node);
            }
        }
    }
    Ok(FileTreeNode::new(
        name,
        rel_path,
        is_dir,
        if is_dir { 0 } else { meta.len() },
        children,
    ))
}

/// Returns `true` when `bytes` appears to be binary data due to NUL bytes, high control-byte density, or pervasive invalid UTF-8 sequences.
///
/// # Arguments
///
/// - `&[u8]` - Leading file bytes to inspect.
/// - `bool` - Whether `bytes` was truncated at a byte cap (tolerates an incomplete trailing multi-byte UTF-8 sequence).
///
/// # Returns
///
/// - `bool` - `true` when the payload should be treated as a binary file rather than UTF-8 text.
#[must_use]
pub(crate) fn is_likely_binary_bytes(bytes: &[u8], truncated: bool) -> bool {
    let sample_len: usize = bytes.len().min(WORKSPACE_BINARY_SNIFF_SAMPLE_BYTES);
    let sample: &[u8] = &bytes[..sample_len];
    if sample.is_empty() {
        return false;
    }
    if sample.contains(&0) {
        return true;
    }
    let mut control_bytes: usize = 0;
    for byte in sample {
        let b: u8 = *byte;
        let is_suspicious_ctrl: bool = (0x01..=0x08).contains(&b)
            || (0x0E..=0x1A).contains(&b)
            || (0x1C..=0x1F).contains(&b)
            || b == 0x7F;
        if is_suspicious_ctrl {
            control_bytes = control_bytes.saturating_add(1);
        }
    }
    if control_bytes.saturating_mul(100)
        >= sample_len.saturating_mul(WORKSPACE_BINARY_CONTROL_RATIO_PCT)
    {
        return true;
    }
    let mut invalid_utf8: usize = 0;
    let mut trailing_incomplete: usize = 0;
    for chunk in sample.utf8_chunks() {
        let bad: &[u8] = chunk.invalid();
        if !bad.is_empty() {
            invalid_utf8 = invalid_utf8.saturating_add(bad.len());
            trailing_incomplete = bad.len();
        } else {
            trailing_incomplete = 0;
        }
    }
    if truncated && trailing_incomplete <= 3 {
        invalid_utf8 = invalid_utf8.saturating_sub(trailing_incomplete);
    }
    let non_text: usize = control_bytes.saturating_add(invalid_utf8);
    non_text.saturating_mul(100) >= sample_len.saturating_mul(WORKSPACE_BINARY_NON_TEXT_RATIO_PCT)
}

/// Reads a bounded UTF-8 file preview from an already-validated canonical file path.
///
/// # Arguments
///
/// - `&Path` - Canonicalized file path authorized by sandbox or approval.
/// - `&str` - Display path label recorded on the returned payload.
/// - `usize` - Maximum byte length returned (`0` falls back to `DEFAULT_MAX_PREVIEW_BYTES`).
///
/// # Returns
///
/// - `Result<FilePreviewPayload, String>` - Preview payload or filesystem error.
pub(crate) fn read_resolved_file(
    resolved: &Path,
    display_path: &str,
    max_bytes: usize,
) -> Result<FilePreviewPayload, String> {
    if !resolved.exists() {
        return Err(ERR_PATH_NOT_FOUND.to_string());
    }
    let meta: Metadata =
        fs::metadata(resolved).map_err(|err: io::Error| format!("metadata error: {err}"))?;
    if meta.is_dir() {
        return Err(ERR_PATH_IS_DIRECTORY.to_string());
    }
    let cap: usize = if max_bytes == 0 {
        DEFAULT_MAX_PREVIEW_BYTES
    } else {
        max_bytes
    };
    let (raw_bytes, truncated): (Vec<u8>, bool) = if meta.len() > cap as u64 {
        let mut buf: Vec<u8> = Vec::with_capacity(cap.min(DEFAULT_MAX_PREVIEW_BYTES));
        let file: File =
            File::open(resolved).map_err(|err: io::Error| format!("read error: {err}"))?;
        let _: usize = file
            .take(cap as u64)
            .read_to_end(&mut buf)
            .map_err(|err: io::Error| format!("read error: {err}"))?;
        (buf, true)
    } else {
        let bytes: Vec<u8> =
            fs::read(resolved).map_err(|err: io::Error| format!("read error: {err}"))?;
        let is_trunc: bool = bytes.len() > cap;
        let out: Vec<u8> = if is_trunc {
            bytes[..cap].to_vec()
        } else {
            bytes
        };
        (out, is_trunc)
    };
    let slice: &[u8] = raw_bytes.as_slice();
    let norm_rel: String = display_path.trim().replace('\\', "/");
    if is_likely_binary_bytes(slice, truncated) {
        let placeholder: String = format!(
            "[Binary file — {} bytes, text preview unavailable]",
            meta.len()
        );
        return Ok(FilePreviewPayload::new(
            norm_rel,
            LANG_TEXT.to_string(),
            placeholder,
            1,
            meta.len(),
            truncated,
        ));
    }
    let content: String = String::from_utf8_lossy(slice).to_string();
    let line_count: usize = if content.is_empty() {
        0
    } else {
        content.lines().count()
    };
    let language: String = detect_code_language(&norm_rel).to_string();
    Ok(FilePreviewPayload::new(
        norm_rel,
        language,
        content,
        line_count,
        meta.len(),
        truncated,
    ))
}

/// Reads a workspace source file with byte-cap safety and automatic syntax language detection.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative file path.
/// - `usize` - Maximum byte length returned (`0` falls back to `DEFAULT_MAX_PREVIEW_BYTES`).
///
/// # Returns
///
/// - `Result<FilePreviewPayload, String>` - Preview payload or filesystem error.
#[cfg(test)]
pub(crate) fn read_workspace_file(
    workspace_root: &Path,
    rel_path: &str,
    max_bytes: usize,
) -> Result<FilePreviewPayload, String> {
    let resolved: PathBuf = resolve_workspace_path(workspace_root, rel_path)?;
    read_resolved_file(&resolved, rel_path, max_bytes)
}

/// Computes a deterministic line-level diff summary between `old_text` and `new_text`.
///
/// # Arguments
///
/// - `&str` - Workspace-relative file path.
/// - `&str` - Original file content.
/// - `&str` - Proposed or written replacement content.
///
/// # Returns
///
/// - `FileDiffPayload` - Full before/after text plus added and removed line counts.
#[must_use]
pub(crate) fn compute_line_diff(rel_path: &str, old_text: &str, new_text: &str) -> FileDiffPayload {
    let old_lines: Vec<&str> = old_text.lines().collect();
    let new_lines: Vec<&str> = new_text.lines().collect();
    let mut old_counts: HashMap<&str, usize> = HashMap::with_capacity(old_lines.len());
    for line in old_lines.iter() {
        let entry: &mut usize = old_counts.entry(*line).or_insert(0);
        *entry += 1;
    }
    let mut shared: usize = 0;
    for line in new_lines.iter() {
        if let Some(count) = old_counts.get_mut(*line)
            && *count > 0
        {
            *count -= 1;
            shared += 1;
        }
    }
    let added: usize = new_lines.len().saturating_sub(shared);
    let removed: usize = old_lines.len().saturating_sub(shared);
    FileDiffPayload::new(
        rel_path.trim().replace('\\', "/"),
        old_text.to_string(),
        new_text.to_string(),
        added,
        removed,
    )
}

/// Atomically writes `new_content` to an already-validated canonical file path and returns the resulting diff.
///
/// # Arguments
///
/// - `&Path` - Canonicalized destination path authorized by sandbox or approval.
/// - `&str` - Display path label recorded on the diff payload.
/// - `&str` - Complete UTF-8 replacement content.
///
/// # Returns
///
/// - `Result<(usize, FileDiffPayload), String>` - Written byte count and computed diff payload.
pub(crate) fn write_resolved_file_atomic(
    resolved: &Path,
    display_path: &str,
    new_content: &str,
) -> Result<(usize, FileDiffPayload), String> {
    reject_hardlink_on_write(resolved)?;
    if let Some(parent) = resolved.parent() {
        fs::create_dir_all(parent).map_err(|err: io::Error| format!("mkdir error: {err}"))?;
    }
    let old_text: String = if resolved.is_file() {
        fs::read_to_string(resolved).unwrap_or_default()
    } else {
        String::new()
    };
    let base_name: &str = resolved
        .file_name()
        .and_then(|val: &OsStr| val.to_str())
        .unwrap_or(DEFAULT_WORKSPACE_LABEL);
    let tmp_name: String = {
        #[cfg(not(target_arch = "wasm32"))]
        {
            format!(
                ".{base_name}.{}{ATOMIC_WRITE_TMP_SUFFIX}",
                next_unique_temp_token()
            )
        }
        #[cfg(target_arch = "wasm32")]
        {
            format!(".{base_name}{ATOMIC_WRITE_TMP_SUFFIX}")
        }
    };
    let tmp_path: PathBuf = resolved.with_file_name(tmp_name);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut tmp_file: File = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)
            .map_err(|err: io::Error| format!("write error: {err}"))?;
        if let Err(err) = tmp_file.write_all(new_content.as_bytes()) {
            let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
            return Err(format!("write error: {err}"));
        }
    }
    #[cfg(target_arch = "wasm32")]
    fs::write(&tmp_path, new_content.as_bytes())
        .map_err(|err: io::Error| format!("write error: {err}"))?;
    if let Err(err) = fs::rename(&tmp_path, resolved) {
        let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
        return Err(format!("rename error: {err}"));
    }
    let diff: FileDiffPayload = compute_line_diff(display_path, &old_text, new_content);
    Ok((new_content.len(), diff))
}

/// Atomically writes `new_content` to `rel_path` inside `workspace_root` and returns the resulting diff.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative destination path.
/// - `&str` - Complete UTF-8 replacement content.
///
/// # Returns
///
/// - `Result<(usize, FileDiffPayload), String>` - Written byte count and computed diff payload.
#[cfg(test)]
pub(crate) fn write_workspace_file_atomic(
    workspace_root: &Path,
    rel_path: &str,
    new_content: &str,
) -> Result<(usize, FileDiffPayload), String> {
    let resolved: PathBuf = resolve_workspace_path(workspace_root, rel_path)?;
    write_resolved_file_atomic(&resolved, rel_path, new_content)
}

/// Returns `true` when `canon_root` equals the OS user home directory or a filesystem root.
///
/// # Arguments
///
/// - `&Path` - Canonicalized workspace root path.
///
/// # Returns
///
/// - `bool` - `true` when scanning without a subdirectory filter would traverse a broad home or root filesystem.
#[must_use]
pub(crate) fn is_workspace_root_broad_home(canon_root: &Path) -> bool {
    if canon_root.parent().is_none() {
        return true;
    }
    for env_key in WORKSPACE_HOME_ENV_VARS {
        if let Ok(home_raw) = env::var(env_key) {
            let trimmed: &str = home_raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            let home_path: PathBuf = PathBuf::from(trimmed);
            let canon_home: PathBuf = home_path.canonicalize().unwrap_or(home_path);
            if canon_home == canon_root {
                return true;
            }
        }
    }
    false
}

/// Returns `true` when `path` carries a known binary or media file extension that should be skipped during text search.
///
/// # Arguments
///
/// - `&Path` - Candidate file path.
///
/// # Returns
///
/// - `bool` - `true` when the extension is in [`BINARY_SEARCH_EXTENSIONS`].
#[must_use]
fn is_binary_search_extension(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|val: &OsStr| val.to_str()) else {
        return false;
    };
    let lower: String = ext.to_ascii_lowercase();
    BINARY_SEARCH_EXTENSIONS.contains(&lower.as_str())
}

/// Returns `true` when `rel_path` satisfies the optional glob filter (matching full relative path or basename when pattern has no `/`).
///
/// # Arguments
///
/// - `Option<&str>` - Optional glob filter string.
/// - `&str` - Workspace-relative `/`-normalized file path.
///
/// # Returns
///
/// - `bool` - `true` when no glob is supplied or `rel_path` matches it.
#[must_use]
fn matches_optional_search_glob(glob_opt: Option<&str>, rel_path: &str) -> bool {
    let Some(raw_pat) = glob_opt.map(str::trim).filter(|s: &&str| !s.is_empty()) else {
        return true;
    };
    if raw_pat.contains('/') {
        glob_pattern_matches(raw_pat, rel_path)
    } else {
        let base_name: &str = rel_path.rsplit('/').next().unwrap_or(rel_path);
        glob_pattern_matches(raw_pat, base_name) || glob_pattern_matches(raw_pat, rel_path)
    }
}

/// Searches workspace text files with strict workspace containment, optional relative path and glob filters, binary skipping, early-stop caps, and a wall-clock deadline.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&WorkspaceSearchOptions` - Scoped search parameters.
///
/// # Returns
///
/// - `Result<WorkspaceSearchOutcome, String>` - Bounded search matches, telemetry, and optional scope warning.
pub(crate) fn search_workspace_text_scoped(
    workspace_root: &Path,
    options: &WorkspaceSearchOptions,
) -> Result<WorkspaceSearchOutcome, String> {
    let raw_query: &str = options.get_query().trim();
    if raw_query.is_empty() {
        return Err(ERR_SEARCH_EMPTY_QUERY.to_string());
    }
    let canon_root: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .map_err(|_: String| ERR_PATH_OUTSIDE_WORKSPACE.to_string())?;
    let rel_scope_raw: &str = options.try_get_rel_path().map(str::trim).unwrap_or("");
    let scan_target: PathBuf =
        if rel_scope_raw.is_empty() || rel_scope_raw == WORKSPACE_ROOT_SCOPE_LABEL {
            canon_root.clone()
        } else {
            let resolved: PathBuf = resolve_workspace_path(&canon_root, rel_scope_raw)?;
            if !resolved.exists() {
                return Err(ERR_PATH_NOT_FOUND.to_string());
            }
            resolved
        };
    let broad_home_unscoped: bool =
        is_workspace_root_broad_home(&canon_root) && scan_target == canon_root;
    let max_depth: usize = if broad_home_unscoped {
        WORKSPACE_HOME_SEARCH_MAX_DEPTH
    } else {
        WORKSPACE_MAX_SEARCH_DEPTH
    };
    let max_files: usize = if broad_home_unscoped {
        WORKSPACE_HOME_SEARCH_MAX_FILES
    } else {
        WORKSPACE_MAX_SEARCH_FILES
    };
    let max_hits: usize = if options.get_max_hits() == 0 {
        WORKSPACE_MAX_SEARCH_HITS_DEFAULT
    } else {
        options.get_max_hits().min(WORKSPACE_MAX_SEARCH_HITS_CAP)
    };
    let count_cap: usize = if broad_home_unscoped {
        max_hits.saturating_add(1)
    } else {
        max_hits
            .saturating_mul(10)
            .min(1_000)
            .max(max_hits.saturating_add(1))
    };
    let context_lines: usize = options
        .get_context_lines()
        .min(WORKSPACE_MAX_SEARCH_CONTEXT_LINES);
    let needle: String = if options.get_case_sensitive() {
        raw_query.to_string()
    } else {
        raw_query.to_ascii_lowercase()
    };
    let mut hits: Vec<String> = Vec::new();
    let mut total_matches: usize = 0;
    let mut files_scanned: usize = 0;
    let mut budget_hit: bool = false;
    #[cfg(not(target_arch = "wasm32"))]
    let mut timed_out: bool = false;
    #[cfg(target_arch = "wasm32")]
    let timed_out: bool = false;
    #[cfg(not(target_arch = "wasm32"))]
    let started: Instant = Instant::now();
    #[cfg(not(target_arch = "wasm32"))]
    let deadline: Duration = Duration::from_millis(WORKSPACE_MAX_SEARCH_DURATION_MS);
    let glob_opt: Option<&str> = options.try_get_glob();
    let mut stack: Vec<(PathBuf, usize)> = vec![(scan_target.clone(), 0)];
    while let Some((current, depth)) = stack.pop() {
        #[cfg(not(target_arch = "wasm32"))]
        if started.elapsed() >= deadline {
            timed_out = true;
            budget_hit = true;
            break;
        }
        if hits.len() >= max_hits || files_scanned >= max_files {
            budget_hit = true;
            break;
        }
        if !is_path_within_canon_root(&canon_root, &current) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&current) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            if depth >= max_depth {
                budget_hit = true;
                continue;
            }
            let Ok(read_dir) = fs::read_dir(&current) else {
                continue;
            };
            let mut children: Vec<PathBuf> = read_dir
                .filter_map(|entry: Result<DirEntry, io::Error>| entry.ok())
                .map(|entry: DirEntry| entry.path())
                .collect();
            children.sort();
            for child in children.into_iter().rev() {
                let child_name: &str = child
                    .file_name()
                    .and_then(|val: &OsStr| val.to_str())
                    .unwrap_or("");
                if IGNORED_WORKSPACE_DIRS.contains(&child_name) {
                    continue;
                }
                if broad_home_unscoped && child_name.starts_with('.') {
                    continue;
                }
                stack.push((child, depth + 1));
            }
            continue;
        }
        if !meta.is_file()
            || meta.len() > MAX_SEARCH_FILE_BYTES
            || is_binary_search_extension(&current)
        {
            continue;
        }
        let rel: String = current
            .strip_prefix(&canon_root)
            .ok()
            .map(|val: &Path| val.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        if rel.is_empty() || !matches_optional_search_glob(glob_opt, &rel) {
            continue;
        }
        files_scanned = files_scanned.saturating_add(1);
        let Ok(raw_bytes) = fs::read(&current) else {
            continue;
        };
        if is_likely_binary_bytes(&raw_bytes, false) {
            continue;
        }
        let Ok(text) = String::from_utf8(raw_bytes) else {
            continue;
        };
        let lines: Vec<&str> = text.lines().collect();
        for (idx, line) in lines.iter().enumerate() {
            let is_match: bool = if options.get_case_sensitive() {
                line.contains(&needle)
            } else {
                line.to_ascii_lowercase().contains(&needle)
            };
            if !is_match {
                continue;
            }
            if options.get_files_only() {
                total_matches = total_matches.saturating_add(1);
                if hits.len() < max_hits {
                    hits.push(rel.clone());
                } else {
                    budget_hit = true;
                }
                break;
            }
            total_matches = total_matches.saturating_add(1);
            if hits.len() < max_hits {
                if context_lines == 0 {
                    hits.push(format!("{rel}:{}: {}", idx + 1, line.trim()));
                } else {
                    let start: usize = idx.saturating_sub(context_lines);
                    let end: usize = (idx + context_lines + 1).min(lines.len());
                    let mut block: String = String::new();
                    for (line_idx, ctx_line) in lines.iter().enumerate().take(end).skip(start) {
                        let sep: char = if line_idx == idx { ':' } else { '-' };
                        if !block.is_empty() {
                            block.push('\n');
                        }
                        block.push_str(&format!(
                            "{rel}{sep}{}{sep} {}",
                            line_idx + 1,
                            ctx_line.trim()
                        ));
                    }
                    hits.push(block);
                }
            } else {
                budget_hit = true;
                if total_matches >= count_cap {
                    break;
                }
            }
        }
        if total_matches >= count_cap {
            budget_hit = true;
            break;
        }
    }
    let scope_path: String = if scan_target == canon_root {
        WORKSPACE_ROOT_SCOPE_LABEL.to_string()
    } else {
        scan_target
            .strip_prefix(&canon_root)
            .ok()
            .map(|p: &Path| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|| WORKSPACE_ROOT_SCOPE_LABEL.to_string())
    };
    let scope_warning: Option<String> = if broad_home_unscoped {
        Some(WORKSPACE_HOME_SCOPE_WARNING.to_string())
    } else {
        None
    };
    let truncated: bool = budget_hit || total_matches > hits.len();
    Ok(WorkspaceSearchOutcome {
        matches: hits,
        total_matches,
        files_scanned,
        truncated,
        timed_out,
        scope_path,
        scope_warning,
    })
}

/// Searches workspace text files for case-insensitive occurrences of `query` up to `max_hits`.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Non-empty substring search query.
/// - `usize` - Maximum number of matching lines returned.
///
/// # Returns
///
/// - `Result<Vec<String>, String>` - Formatted `rel_path:line: content` hits.
pub(crate) fn search_workspace_text(
    workspace_root: &Path,
    query: &str,
    max_hits: usize,
) -> Result<Vec<String>, String> {
    let (hits, _, _): (Vec<String>, usize, bool) =
        search_workspace_text_counted(workspace_root, query, max_hits)?;
    Ok(hits)
}

/// Searches workspace text files for case-insensitive occurrences of `query`, returning bounded `max_hits` lines alongside exact `total_matches` and `truncated` flag.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Non-empty substring search query.
/// - `usize` - Maximum number of matching lines retained in the returned vector.
///
/// # Returns
///
/// - `Result<(Vec<String>, usize, bool), String>` - Tuple of `(hits, total_matches, truncated)`.
pub(crate) fn search_workspace_text_counted(
    workspace_root: &Path,
    query: &str,
    max_hits: usize,
) -> Result<(Vec<String>, usize, bool), String> {
    let needle: String = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return Ok((Vec::new(), 0, false));
    }
    let canon_root: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .map_err(|_: String| ERR_PATH_OUTSIDE_WORKSPACE.to_string())?;
    let broad_home: bool = is_workspace_root_broad_home(&canon_root);
    let max_depth: usize = if broad_home {
        WORKSPACE_HOME_SEARCH_MAX_DEPTH
    } else {
        WORKSPACE_MAX_SEARCH_DEPTH
    };
    let max_files: usize = if broad_home {
        WORKSPACE_HOME_SEARCH_MAX_FILES
    } else {
        WORKSPACE_MAX_SEARCH_FILES
    };
    let mut hits: Vec<String> = Vec::new();
    let mut total_matches: usize = 0;
    let mut files_scanned: usize = 0;
    let mut budget_hit: bool = false;
    let cap: usize = max_hits.max(1);
    #[cfg(not(target_arch = "wasm32"))]
    let started: Instant = Instant::now();
    #[cfg(not(target_arch = "wasm32"))]
    let deadline: Duration = Duration::from_millis(WORKSPACE_MAX_SEARCH_DURATION_MS);
    let mut stack: Vec<(PathBuf, usize)> = vec![(canon_root.clone(), 0)];
    while let Some((current, depth)) = stack.pop() {
        #[cfg(not(target_arch = "wasm32"))]
        if started.elapsed() >= deadline {
            budget_hit = true;
            break;
        }
        if files_scanned >= max_files {
            budget_hit = true;
            break;
        }
        if !is_path_within_canon_root(&canon_root, &current) {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&current) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            if depth >= max_depth {
                budget_hit = true;
                continue;
            }
            let Ok(read_dir) = fs::read_dir(&current) else {
                continue;
            };
            let mut children: Vec<PathBuf> = read_dir
                .filter_map(|entry: Result<DirEntry, io::Error>| entry.ok())
                .map(|entry: DirEntry| entry.path())
                .collect();
            children.sort();
            for child in children.into_iter().rev() {
                let child_name: &str = child
                    .file_name()
                    .and_then(|val: &OsStr| val.to_str())
                    .unwrap_or("");
                if IGNORED_WORKSPACE_DIRS.contains(&child_name) {
                    continue;
                }
                if broad_home && child_name.starts_with('.') {
                    continue;
                }
                stack.push((child, depth + 1));
            }
            continue;
        }
        if !meta.is_file()
            || meta.len() > MAX_SEARCH_FILE_BYTES
            || is_binary_search_extension(&current)
        {
            continue;
        }
        files_scanned = files_scanned.saturating_add(1);
        let Ok(raw_bytes) = fs::read(&current) else {
            continue;
        };
        if is_likely_binary_bytes(&raw_bytes, false) {
            continue;
        }
        let Ok(text) = String::from_utf8(raw_bytes) else {
            continue;
        };
        let rel: String = current
            .strip_prefix(&canon_root)
            .ok()
            .map(|val: &Path| val.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        for (idx, line) in text.lines().enumerate() {
            if line.to_ascii_lowercase().contains(&needle) {
                total_matches = total_matches.saturating_add(1);
                if hits.len() < cap {
                    hits.push(format!("{rel}:{}: {}", idx + 1, line.trim()));
                }
            }
        }
    }
    let truncated: bool = budget_hit || total_matches > hits.len();
    Ok((hits, total_matches, truncated))
}

/// Inspects metadata for an already-validated canonical path.
///
/// # Arguments
///
/// - `&Path` - Canonicalized path authorized by sandbox or approval.
/// - `&str` - Display path label recorded on the metadata snapshot.
///
/// # Returns
///
/// - `Result<WorkspaceFileStat, String>` - Structured metadata snapshot or filesystem error.
pub(crate) fn stat_resolved_path(
    resolved: &Path,
    display_path: &str,
) -> Result<WorkspaceFileStat, String> {
    let norm_rel: String = display_path
        .trim()
        .trim_start_matches("./")
        .replace('\\', "/");
    let display_rel: String = if norm_rel.is_empty() {
        WORKSPACE_ROOT_SCOPE_LABEL.to_string()
    } else {
        norm_rel
    };
    if !resolved.exists() {
        return Ok(WorkspaceFileStat {
            path: display_rel,
            exists: false,
            is_file: false,
            is_dir: false,
            byte_len: 0,
            line_count: 0,
            is_binary: false,
            language: LANG_TEXT.to_string(),
            readonly: false,
            modified_unix_secs: 0,
        });
    }
    let meta: Metadata =
        fs::metadata(resolved).map_err(|err: io::Error| format!("metadata error: {err}"))?;
    let is_file: bool = meta.is_file();
    let is_dir: bool = meta.is_dir();
    let byte_len: u64 = if is_file { meta.len() } else { 0 };
    let readonly: bool = meta.permissions().readonly();
    #[cfg(not(target_arch = "wasm32"))]
    let modified_unix_secs: u64 = meta
        .modified()
        .ok()
        .and_then(|t: SystemTime| t.duration_since(UNIX_EPOCH).ok())
        .map(|d: Duration| d.as_secs())
        .unwrap_or(0);
    #[cfg(target_arch = "wasm32")]
    let modified_unix_secs: u64 = 0;
    let language: String = if is_file {
        detect_code_language(&display_rel).to_string()
    } else {
        LANG_TEXT.to_string()
    };
    let mut is_binary: bool = false;
    let mut line_count: usize = 0;
    if is_file && byte_len <= MAX_SEARCH_FILE_BYTES {
        if let Ok(bytes) = fs::read(resolved) {
            is_binary = is_likely_binary_bytes(&bytes, false);
            if !is_binary && let Ok(text) = String::from_utf8(bytes) {
                line_count = text.lines().count();
            }
        }
    } else if is_file {
        is_binary = is_binary_search_extension(resolved);
    }
    Ok(WorkspaceFileStat {
        path: display_rel,
        exists: true,
        is_file,
        is_dir,
        byte_len,
        line_count,
        is_binary,
        language,
        readonly,
        modified_unix_secs,
    })
}

/// Inspects metadata for a workspace-relative path without exposing files outside `workspace_root`.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative path to inspect.
///
/// # Returns
///
/// - `Result<WorkspaceFileStat, String>` - Structured metadata snapshot or boundary error.
pub(crate) fn stat_workspace_path(
    workspace_root: &Path,
    rel_path: &str,
) -> Result<WorkspaceFileStat, String> {
    let resolved: PathBuf = resolve_workspace_path(workspace_root, rel_path)?;
    stat_resolved_path(&resolved, rel_path)
}

/// Extracts top-level structural symbols and section headings from an already-validated canonical file path.
///
/// # Arguments
///
/// - `&Path` - Canonicalized source file path authorized by sandbox or approval.
/// - `&str` - Display path label used to detect syntax language.
/// - `usize` - Maximum outline items retained (`0` defaults to [`WORKSPACE_OUTLINE_MAX_ITEMS`]).
///
/// # Returns
///
/// - `Result<Vec<WorkspaceOutlineEntry>, String>` - Ordered symbol/heading outline entries or error.
pub(crate) fn outline_resolved_file(
    resolved: &Path,
    display_path: &str,
    max_items: usize,
) -> Result<Vec<WorkspaceOutlineEntry>, String> {
    let preview: FilePreviewPayload =
        read_resolved_file(resolved, display_path, MAX_SEARCH_FILE_BYTES as usize)?;
    let cap: usize = if max_items == 0 {
        WORKSPACE_OUTLINE_MAX_ITEMS
    } else {
        max_items.min(WORKSPACE_OUTLINE_MAX_ITEMS)
    };
    let language: &str = preview.get_language().as_str();
    let mut out: Vec<WorkspaceOutlineEntry> = Vec::new();
    for (idx, raw_line) in preview.get_content().lines().enumerate() {
        if out.len() >= cap {
            break;
        }
        let trimmed: &str = raw_line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        if language == LANG_MARKDOWN {
            if trimmed.starts_with('#') {
                let heading: &str = trimmed.trim_start_matches('#').trim();
                if !heading.is_empty() {
                    out.push(WorkspaceOutlineEntry {
                        kind: OUTLINE_KIND_HEADING.to_string(),
                        name: heading.to_string(),
                        line: idx + 1,
                    });
                }
            }
            continue;
        }
        if language == LANG_TOML {
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                let sec: &str = trimmed.trim_matches(|c: char| c == '[' || c == ']').trim();
                if !sec.is_empty() {
                    out.push(WorkspaceOutlineEntry {
                        kind: OUTLINE_KIND_SECTION.to_string(),
                        name: sec.to_string(),
                        line: idx + 1,
                    });
                }
            }
            continue;
        }
        if let Some((kind, name)) = extract_code_outline_symbol(trimmed) {
            out.push(WorkspaceOutlineEntry {
                kind: kind.to_string(),
                name,
                line: idx + 1,
            });
        }
    }
    Ok(out)
}

/// Extracts top-level structural symbols and section headings from a workspace source file.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative file path.
/// - `usize` - Maximum outline items retained (`0` defaults to [`WORKSPACE_OUTLINE_MAX_ITEMS`]).
///
/// # Returns
///
/// - `Result<Vec<WorkspaceOutlineEntry>, String>` - Ordered symbol/heading outline entries or error.
pub(crate) fn outline_workspace_file(
    workspace_root: &Path,
    rel_path: &str,
    max_items: usize,
) -> Result<Vec<WorkspaceOutlineEntry>, String> {
    let resolved: PathBuf = resolve_workspace_path(workspace_root, rel_path)?;
    outline_resolved_file(&resolved, rel_path, max_items)
}

/// Extracts a `(kind, name)` pair from a trimmed source line when it declares a symbol.
///
/// # Arguments
///
/// - `&str` - Left-trimmed source code line.
///
/// # Returns
///
/// - `Option<(&'static str, String)>` - Detected symbol kind and identifier when matched.
#[must_use]
fn extract_code_outline_symbol(trimmed: &str) -> Option<(&'static str, String)> {
    let mut rest: &str = trimmed;
    loop {
        let mut stripped: bool = false;
        for prefix in OUTLINE_QUALIFIER_PREFIXES {
            if let Some(next) = rest.strip_prefix(prefix) {
                if prefix == OUTLINE_PYTHON_DEF_PREFIX {
                    let sym: String = take_outline_ident(next);
                    if !sym.is_empty() {
                        return Some((OUTLINE_KIND_FN, sym));
                    }
                    return None;
                }
                rest = next.trim_start();
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }
    for (kw, kind) in OUTLINE_RUST_PREFIXES {
        if let Some(after) = rest.strip_prefix(kw) {
            let sym: String = if kind == OUTLINE_KIND_IMPL {
                after
                    .split('{')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .chars()
                    .take(80)
                    .collect()
            } else {
                take_outline_ident(after)
            };
            if !sym.is_empty() {
                return Some((kind, sym));
            }
            return None;
        }
    }
    None
}

/// Extracts the leading identifier token from a declaration tail string.
///
/// # Arguments
///
/// - `&str` - Declaration substring immediately following a keyword.
///
/// # Returns
///
/// - `String` - Leading identifier characters or empty string.
#[must_use]
fn take_outline_ident(input: &str) -> String {
    let trimmed: &str = input.trim_start();
    let body: &str = trimmed.strip_prefix("r#").unwrap_or(trimmed);
    body.chars()
        .take_while(|c: &char| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

/// Builds a read-only [`SandboxEngine`] for Git inspection that includes any enclosing Git repository root and worktree `.git` common directories.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
///
/// # Returns
///
/// - `SandboxEngine` - Configured read-only sandbox engine for Git queries.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn build_readonly_git_sandbox(workspace_root: &Path) -> SandboxEngine {
    let mut policy: SandboxPolicy = SandboxPolicy::read_only(workspace_root.to_path_buf());
    let mut read_roots: Vec<PathBuf> = Vec::new();
    if let Some(repo_root) = find_enclosing_git_repo_root(workspace_root) {
        read_roots.push(repo_root);
    }
    for git_dir in resolve_enclosing_git_dirs(workspace_root) {
        if !read_roots.iter().any(|p: &PathBuf| p == &git_dir) {
            read_roots.push(git_dir);
        }
    }
    if !read_roots.is_empty() {
        let _: &mut SandboxPolicy = policy.set_allowed_read_paths(read_roots);
    }
    SandboxEngine::new(policy)
}

/// Reads the committed `HEAD` revision of `rel_path` inside `workspace_root` for read-only Git diff inspection.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative POSIX file path.
///
/// # Returns
///
/// - `Option<String>` - Committed UTF-8 file text from `HEAD`, or `None` if untracked or unavailable.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn read_git_head_file(workspace_root: &Path, rel_path: &str) -> Option<String> {
    let sandbox: SandboxEngine = build_readonly_git_sandbox(workspace_root);
    let trimmed: &str = rel_path.trim().trim_start_matches('/');
    if trimmed.is_empty() || trimmed.contains("..") {
        return None;
    }
    let resolved: PathBuf = resolve_workspace_path(workspace_root, trimmed).ok()?;
    if !sandbox
        .check_path(&resolved, SandboxAccessKind::Read)
        .is_allowed()
    {
        return None;
    }
    let spec: String = format!("HEAD:{trimmed}");
    let mut req: SandboxCommandRequest = SandboxCommandRequest::program(
        WORKSPACE_GIT_BIN.to_string(),
        vec![WORKSPACE_GIT_SHOW.to_string(), spec],
    );
    let _: &mut SandboxCommandRequest = req.set_cwd(Some(workspace_root.to_path_buf()));
    let out: SandboxCommandOutput = sandbox.execute_blocking(&req).ok()?;
    if out.get_exit_code() != 0 {
        return None;
    }
    Some(out.get_stdout().clone())
}

/// WebAssembly stub returning `None` for local Git `HEAD` blob reads.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory (unused on WebAssembly).
/// - `&str` - Workspace-relative file path (unused on WebAssembly).
///
/// # Returns
///
/// - `Option<String>` - Always returns `None` on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn read_git_head_file(_workspace_root: &Path, _rel_path: &str) -> Option<String> {
    None
}

/// Finds the nearest enclosing canonical Git repository root above `workspace_root`, skipping the filesystem root, OS/persistent home directories, and system temp directory.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory (possibly a nested directory or symlink into a repository).
///
/// # Returns
///
/// - `Option<PathBuf>` - Canonical ancestor directory containing `.git`, or `None` when none qualifies.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn find_enclosing_git_repo_root(workspace_root: &Path) -> Option<PathBuf> {
    let canon_ws: PathBuf = workspace_root.canonicalize().ok()?;
    let os_home: Option<PathBuf> =
        resolve_home_dir().and_then(|dir: PathBuf| dir.canonicalize().ok());
    let persist_home: Option<PathBuf> =
        resolve_persistent_home_dir().and_then(|dir: PathBuf| dir.canonicalize().ok());
    let tmp_root: Option<PathBuf> = env::temp_dir().canonicalize().ok();
    for ancestor in canon_ws.ancestors().skip(1) {
        if ancestor.parent().is_none() {
            break;
        }
        if os_home.as_deref() == Some(ancestor)
            || persist_home.as_deref() == Some(ancestor)
            || tmp_root.as_deref() == Some(ancestor)
        {
            continue;
        }
        if matches!(ancestor.join(SB_GIT_DIR).try_exists(), Ok(true)) {
            return Some(ancestor.to_path_buf());
        }
    }
    None
}

/// Reads live `git status --porcelain=v1 --ignored=matching -uall` output for `workspace_root`.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
///
/// # Returns
///
/// - `String` - Raw porcelain status lines, or empty string when not a Git repository.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn read_workspace_git_porcelain(workspace_root: &Path) -> String {
    let sandbox: SandboxEngine = build_readonly_git_sandbox(workspace_root);
    let mut req: SandboxCommandRequest = SandboxCommandRequest::program(
        WORKSPACE_GIT_BIN.to_string(),
        vec![
            WORKSPACE_GIT_STATUS.to_string(),
            WORKSPACE_GIT_PORCELAIN_FLAG.to_string(),
            WORKSPACE_GIT_IGNORED_FLAG.to_string(),
            WORKSPACE_GIT_UNTRACKED_FLAG.to_string(),
        ],
    );
    let _: &mut SandboxCommandRequest = req.set_cwd(Some(workspace_root.to_path_buf()));
    let Ok(out) = sandbox.execute_blocking(&req) else {
        return String::new();
    };
    if out.get_exit_code() != 0 {
        return String::new();
    }
    out.get_stdout().clone()
}

/// WebAssembly stub returning an empty Git status string when native Git CLI is unavailable.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory (unused on WebAssembly).
///
/// # Returns
///
/// - `String` - Always returns an empty string on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn read_workspace_git_porcelain(_workspace_root: &Path) -> String {
    String::new()
}

/// Computes a read-only [`FileDiffPayload`] comparing committed Git `HEAD` against `current_text` for `rel_path`.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative POSIX file path.
/// - `&str` - Current working-tree UTF-8 content on disk.
///
/// # Returns
///
/// - `FileDiffPayload` - Read-only diff payload between `HEAD` (or `current_text` when untracked) and `current_text`.
#[must_use]
pub(crate) fn compute_workspace_git_diff(
    workspace_root: &Path,
    rel_path: &str,
    current_text: &str,
) -> FileDiffPayload {
    let old_text: String =
        read_git_head_file(workspace_root, rel_path).unwrap_or_else(|| current_text.to_string());
    compute_line_diff(rel_path, &old_text, current_text)
}
