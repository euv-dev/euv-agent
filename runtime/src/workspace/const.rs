/// Directory names completely hidden from Explorer tree scans.
pub const HIDDEN_WORKSPACE_DIRS: [&str; 2] = [".git", ".euv-swarm"];

/// Heavy build, dependency, or OS user-home system directories shown collapsed in Explorer without recursive traversal.
pub const COLLAPSED_IGNORED_DIRS: [&str; 16] = [
    "target",
    "node_modules",
    "dist",
    "www",
    "build",
    ".euv-updates",
    "Library",
    "Applications",
    "Movies",
    "Music",
    "Pictures",
    ".Trash",
    ".cargo",
    ".rustup",
    ".cache",
    ".npm",
];

/// Directory names skipped during recursive workspace text grep scans.
pub const IGNORED_WORKSPACE_DIRS: [&str; 6] = [
    ".git",
    "target",
    "node_modules",
    ".euv-swarm",
    "dist",
    "www",
];

/// Maximum number of file entries returned by a single directory scan to guarantee bounded memory.
pub const MAX_TREE_ENTRIES: usize = 2000;

/// Maximum text file byte size searched by workspace grep (1 MiB).
pub const MAX_SEARCH_FILE_BYTES: u64 = 1024 * 1024;

/// Maximum text file byte size accepted by `edit_file` and ranged `read_file` (16 MiB).
pub const MAX_EDIT_FILE_BYTES: usize = 16 * 1024 * 1024;

/// Default maximum number of matching lines returned by `search_files` while still counting all matches.
pub const WORKSPACE_MAX_SEARCH_HITS_DEFAULT: usize = 40;

/// Error returned when `edit_file` targets a file larger than `MAX_EDIT_FILE_BYTES` to prevent silent truncation.
pub const ERR_EDIT_FILE_TOO_LARGE: &str =
    "file exceeds maximum safe edit_file byte limit (16 MiB); refusing to truncate";

/// Language identifier for Rust source files.
pub const LANG_RUST: &str = "rust";

/// Language identifier for TypeScript source files.
pub const LANG_TYPESCRIPT: &str = "typescript";

/// Language identifier for JavaScript source files.
pub const LANG_JAVASCRIPT: &str = "javascript";

/// Language identifier for Python source files.
pub const LANG_PYTHON: &str = "python";

/// Language identifier for JSON documents.
pub const LANG_JSON: &str = "json";

/// Language identifier for TOML manifests.
pub const LANG_TOML: &str = "toml";

/// Language identifier for YAML files.
pub const LANG_YAML: &str = "yaml";

/// Language identifier for Markdown documents.
pub const LANG_MARKDOWN: &str = "markdown";

/// Language identifier for shell scripts.
pub const LANG_BASH: &str = "bash";

/// Language identifier for HTML files.
pub const LANG_HTML: &str = "html";

/// Language identifier for CSS files.
pub const LANG_CSS: &str = "css";

/// Language identifier for Go source files.
pub const LANG_GO: &str = "go";

/// Language identifier for SQL files.
pub const LANG_SQL: &str = "sql";

/// Language identifier for Swift source files.
pub const LANG_SWIFT: &str = "swift";

/// Language identifier for Kotlin source files.
pub const LANG_KOTLIN: &str = "kotlin";

/// Language identifier for Java source files.
pub const LANG_JAVA: &str = "java";

/// Language identifier for C/C++ source files.
pub const LANG_CPP: &str = "cpp";

/// Fallback language identifier for unrecognized extensions.
pub const LANG_TEXT: &str = "text";

/// Temporary file suffix used during crash-safe atomic workspace file writes.
pub const ATOMIC_WRITE_TMP_SUFFIX: &str = ".euv-agent-tmp";

/// Error returned when a requested path escapes the configured workspace root.
pub const ERR_PATH_OUTSIDE_WORKSPACE: &str = "path escapes workspace root boundary";

/// Error returned when a target path does not exist on disk.
pub const ERR_PATH_NOT_FOUND: &str = "requested workspace path does not exist";

/// Error returned when attempting to read a directory as a source file.
pub const ERR_PATH_IS_DIRECTORY: &str = "cannot preview directory as text file";

/// Default display root label when workspace path lacks a file name.
pub const DEFAULT_WORKSPACE_LABEL: &str = "workspace";

/// Extension literal for JSON files.
pub const EXT_JSON: &str = "json";

/// Extension literal for TOML files.
pub const EXT_TOML: &str = "toml";

/// Extension literal for YAML files.
pub const EXT_YAML: &str = "yaml";

/// Extension literal for bash shell scripts.
pub const EXT_BASH: &str = "bash";

/// Extension literal for HTML documents.
pub const EXT_HTML: &str = "html";

/// Extension literal for Swift source files.
pub const EXT_SWIFT: &str = "swift";

/// Extension literal for Java source files.
pub const EXT_JAVA: &str = "java";

/// Git executable binary name used for read-only HEAD diff inspection.
pub const WORKSPACE_GIT_BIN: &str = "git";

/// Git subcommand reading committed file blobs from `HEAD`.
pub const WORKSPACE_GIT_SHOW: &str = "show";

/// Git subcommand inspecting working-tree and index status decorations.
pub const WORKSPACE_GIT_STATUS: &str = "status";

/// Git flag requesting machine-readable v1 porcelain status output.
pub const WORKSPACE_GIT_PORCELAIN_FLAG: &str = "--porcelain=v1";

/// Git flag including matching `.gitignore`-d directories and files (`!!`).
pub const WORKSPACE_GIT_IGNORED_FLAG: &str = "--ignored=matching";

/// Git flag expanding untracked directories to individual file paths.
pub const WORKSPACE_GIT_UNTRACKED_FLAG: &str = "-uall";

/// Leading byte sample cap inspected when detecting binary workspace files.
pub(crate) const WORKSPACE_BINARY_SNIFF_SAMPLE_BYTES: usize = 8_192;

/// Minimum percentage of non-whitespace ASCII control bytes marking a file as binary.
pub(crate) const WORKSPACE_BINARY_CONTROL_RATIO_PCT: usize = 10;

/// Minimum combined percentage of control and invalid UTF-8 bytes marking a file as binary.
pub(crate) const WORKSPACE_BINARY_NON_TEXT_RATIO_PCT: usize = 30;
