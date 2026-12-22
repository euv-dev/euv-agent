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

/// Directory names skipped during recursive workspace text grep and glob scans.
pub const IGNORED_WORKSPACE_DIRS: [&str; 53] = [
    ".git",
    ".hg",
    ".svn",
    "target",
    "node_modules",
    ".euv-swarm",
    ".euv-updates",
    ".euv-agent",
    "dist",
    "www",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".turbo",
    ".parcel-cache",
    ".venv",
    "venv",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    "Pods",
    "DerivedData",
    ".gradle",
    ".m2",
    "vendor",
    ".idea",
    ".vscode",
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
    ".pnpm-store",
    ".yarn",
    ".local",
    ".docker",
    ".colima",
    ".orbstack",
    ".android",
    ".nvm",
    ".pyenv",
    ".rbenv",
    ".sdkman",
    ".hermes",
    ".gemini",
    ".codex",
];

/// Binary and media file extensions skipped immediately before reading during workspace text search.
pub const BINARY_SEARCH_EXTENSIONS: [&str; 38] = [
    "png", "jpg", "jpeg", "gif", "webp", "ico", "bmp", "pdf", "zip", "tar", "gz", "bz2", "xz",
    "7z", "rar", "wasm", "o", "a", "so", "dylib", "dll", "exe", "class", "jar", "pyc", "mp3",
    "mp4", "mov", "avi", "mkv", "wav", "flac", "ttf", "otf", "woff", "woff2", "sqlite", "db",
];

/// Maximum number of file entries returned by a single directory scan to guarantee bounded memory.
pub const MAX_TREE_ENTRIES: usize = 2000;

/// Maximum text file byte size searched by workspace grep (1 MiB).
pub const MAX_SEARCH_FILE_BYTES: u64 = 1024 * 1024;

/// Maximum text file byte size accepted by `edit_file` and ranged `read_file` (16 MiB).
pub const MAX_EDIT_FILE_BYTES: usize = 16 * 1024 * 1024;

/// Default maximum number of matching lines returned by `search_files`.
pub const WORKSPACE_MAX_SEARCH_HITS_DEFAULT: usize = 40;

/// Hard upper bound on matching entries returned by `search_files`.
pub const WORKSPACE_MAX_SEARCH_HITS_CAP: usize = 200;

/// Maximum context lines before and after each match returned by `search_files`.
pub const WORKSPACE_MAX_SEARCH_CONTEXT_LINES: usize = 5;

/// Maximum directory recursion depth during normal project workspace search.
pub const WORKSPACE_MAX_SEARCH_DEPTH: usize = 16;

/// Reduced recursion depth enforced when workspace root is an un-scoped home or filesystem root.
pub const WORKSPACE_HOME_SEARCH_MAX_DEPTH: usize = 3;

/// Maximum text files read during a single project workspace search call.
pub const WORKSPACE_MAX_SEARCH_FILES: usize = 4_000;

/// Reduced file scan budget enforced when workspace root is an un-scoped home or filesystem root.
pub const WORKSPACE_HOME_SEARCH_MAX_FILES: usize = 600;

/// Wall-clock deadline in milliseconds for a single workspace search or glob call.
pub const WORKSPACE_MAX_SEARCH_DURATION_MS: u64 = 3_000;

/// Maximum outline symbol entries extracted by `file_outline`.
pub const WORKSPACE_OUTLINE_MAX_ITEMS: usize = 200;

/// Maximum files read in a single `batch_read_files` call.
pub const WORKSPACE_BATCH_READ_MAX_FILES: usize = 16;

/// Maximum combined characters returned across all slices in `batch_read_files`.
pub const WORKSPACE_BATCH_READ_MAX_CHARS: usize = 64_000;

/// Advisory warning emitted when searching an un-scoped user home or filesystem root without `path`.
pub const WORKSPACE_HOME_SCOPE_WARNING: &str = "workspace root is the user home or filesystem root without a `path` filter; search was capped to depth 3 and 600 files (pass a relative `path` or switch workspace with `client_set_workspace`)";

/// Error returned when `search_files` receives an empty query string.
pub const ERR_SEARCH_EMPTY_QUERY: &str = "search query must not be empty";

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

/// Outline symbol kind label for function declarations.
pub(crate) const OUTLINE_KIND_FN: &str = "fn";

/// Outline symbol kind label for struct declarations.
pub(crate) const OUTLINE_KIND_STRUCT: &str = "struct";

/// Outline symbol kind label for enum declarations.
pub(crate) const OUTLINE_KIND_ENUM: &str = "enum";

/// Outline symbol kind label for trait declarations.
pub(crate) const OUTLINE_KIND_TRAIT: &str = "trait";

/// Outline symbol kind label for impl blocks.
pub(crate) const OUTLINE_KIND_IMPL: &str = "impl";

/// Outline symbol kind label for module declarations.
pub(crate) const OUTLINE_KIND_MOD: &str = "mod";

/// Outline symbol kind label for constant or static declarations.
pub(crate) const OUTLINE_KIND_CONST: &str = "const";

/// Outline symbol kind label for type aliases.
pub(crate) const OUTLINE_KIND_TYPE: &str = "type";

/// Outline symbol kind label for class declarations.
pub(crate) const OUTLINE_KIND_CLASS: &str = "class";

/// Outline symbol kind label for interface declarations.
pub(crate) const OUTLINE_KIND_INTERFACE: &str = "interface";

/// Outline symbol kind label for Markdown headings.
pub(crate) const OUTLINE_KIND_HEADING: &str = "heading";

/// Outline symbol kind label for TOML/INI section headers.
pub(crate) const OUTLINE_KIND_SECTION: &str = "section";

/// Environment variable names checked when detecting whether a workspace root is a broad OS home directory.
pub(crate) const WORKSPACE_HOME_ENV_VARS: [&str; 2] = ["HOME", "USERPROFILE"];

/// Default scope path marker representing the workspace root directory.
pub(crate) const WORKSPACE_ROOT_SCOPE_LABEL: &str = ".";

/// Rust keyword prefixes recognized by `outline_workspace_file`.
pub(crate) const OUTLINE_RUST_PREFIXES: [(&str, &str); 13] = [
    ("fn ", OUTLINE_KIND_FN),
    ("struct ", OUTLINE_KIND_STRUCT),
    ("enum ", OUTLINE_KIND_ENUM),
    ("trait ", OUTLINE_KIND_TRAIT),
    ("impl ", OUTLINE_KIND_IMPL),
    ("impl<", OUTLINE_KIND_IMPL),
    ("mod ", OUTLINE_KIND_MOD),
    ("const ", OUTLINE_KIND_CONST),
    ("type ", OUTLINE_KIND_TYPE),
    ("function ", OUTLINE_KIND_FN),
    ("func ", OUTLINE_KIND_FN),
    ("class ", OUTLINE_KIND_CLASS),
    ("interface ", OUTLINE_KIND_INTERFACE),
];

/// Python function keyword prefix recognized by `outline_workspace_file`.
pub(crate) const OUTLINE_PYTHON_DEF_PREFIX: &str = "def ";

/// Visibility and async/unsafe qualifier prefixes stripped before matching outline declarations.
pub(crate) const OUTLINE_QUALIFIER_PREFIXES: [&str; 12] = [
    "pub(crate) ",
    "pub(super) ",
    "pub ",
    "export default ",
    "export ",
    "async ",
    "unsafe ",
    "default ",
    "abstract ",
    "declare ",
    "static ",
    "def ",
];
