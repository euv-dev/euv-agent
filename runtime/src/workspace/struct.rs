use super::*;

/// Static namespace for workspace file inspection, search, and Git diff helpers.
pub struct WorkspaceTools;

/// Scoped text search options strictly confined inside the active workspace root.
#[derive(Clone, Debug, Data)]
pub struct WorkspaceSearchOptions {
    /// Non-empty literal text query to locate.
    pub(crate) query: String,
    /// Optional workspace-relative subdirectory or file path restricting the scan scope.
    #[get(skip)]
    pub(crate) rel_path: Option<String>,
    /// Optional glob filter matched against workspace-relative file paths (for example `"*.rs"`).
    #[get(skip)]
    pub(crate) glob: Option<String>,
    /// Whether matching is case-sensitive (`false` defaults to ASCII case-insensitive).
    #[get(type(copy))]
    pub(crate) case_sensitive: bool,
    /// When `true`, returns only deduplicated matching file paths instead of matching lines.
    #[get(type(copy))]
    pub(crate) files_only: bool,
    /// Optional number of surrounding context lines (`0..=5`) included around each match.
    #[get(type(copy))]
    pub(crate) context_lines: usize,
    /// Maximum number of results retained before stopping early.
    #[get(type(copy))]
    pub(crate) max_hits: usize,
}

/// Bounded structured result returned by scoped workspace text search.
#[derive(Clone, Debug, Data)]
pub struct WorkspaceSearchOutcome {
    /// Formatted matching lines (`rel_path:line: content`) or relative file paths when `files_only` is set.
    pub(crate) matches: Vec<String>,
    /// Total matching lines or files observed prior to early-stop or budget cap.
    #[get(type(copy))]
    pub(crate) total_matches: usize,
    /// Number of candidate workspace files inspected during this call.
    #[get(type(copy))]
    pub(crate) files_scanned: usize,
    /// Whether additional matches or files remained when the result, file, or time cap stopped scanning.
    #[get(type(copy))]
    pub(crate) truncated: bool,
    /// Whether the scan stopped due to the wall-clock time budget.
    #[get(type(copy))]
    pub(crate) timed_out: bool,
    /// Normalized workspace-relative path actually searched (`"."` for workspace root).
    pub(crate) scope_path: String,
    /// Optional scope warning emitted when searching a broad home/root directory without `path`.
    #[get(skip)]
    pub(crate) scope_warning: Option<String>,
}

/// Single structural symbol or heading entry extracted by `file_outline`.
#[derive(Clone, Debug, Serialize, Deserialize, Data)]
pub struct WorkspaceOutlineEntry {
    /// Structural kind label (`fn`, `struct`, `enum`, `trait`, `impl`, `mod`, `const`, `class`, `heading`, etc.).
    pub(crate) kind: String,
    /// Extracted symbol or heading display name.
    pub(crate) name: String,
    /// 1-based line number where the symbol or heading begins.
    #[get(type(copy))]
    pub(crate) line: usize,
}

/// Structured filesystem metadata snapshot for a workspace-relative path.
#[derive(Clone, Debug, Serialize, Deserialize, Data)]
pub struct WorkspaceFileStat {
    /// Normalized workspace-relative path.
    pub(crate) path: String,
    /// Whether the target currently exists on disk.
    #[get(type(copy))]
    pub(crate) exists: bool,
    /// Whether the target is a regular file.
    #[get(type(copy))]
    pub(crate) is_file: bool,
    /// Whether the target is a directory.
    #[get(type(copy))]
    pub(crate) is_dir: bool,
    /// File size in bytes (`0` for missing targets or directories).
    #[get(type(copy))]
    pub(crate) byte_len: u64,
    /// Line count for non-binary text files up to `MAX_SEARCH_FILE_BYTES`, or `0`.
    #[get(type(copy))]
    pub(crate) line_count: usize,
    /// Whether leading bytes indicate binary content.
    #[get(type(copy))]
    pub(crate) is_binary: bool,
    /// Detected syntax highlighting language identifier.
    pub(crate) language: String,
    /// Whether filesystem permissions mark the entry read-only.
    #[get(type(copy))]
    pub(crate) readonly: bool,
    /// Last modification timestamp in seconds since Unix epoch (`0` when unavailable).
    #[get(type(copy))]
    pub(crate) modified_unix_secs: u64,
}
