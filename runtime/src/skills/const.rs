/// Relative `.agents` skills root directory inside a workspace or user home directory.
pub const DOT_AGENTS_SKILLS_REL_DIR: &str = ".agents/skills";

/// Persistent JSON filename stored under `~/.euv-agent/` tracking URL provenance for managed `.agents` skills.
pub const SKILL_SOURCES_FILE_NAME: &str = "skill_sources.json";

/// Temporary file extension used for atomic write-and-rename persistence of `SKILL.md` and `skill_sources.json`.
pub const SKILL_STORE_TMP_EXT: &str = "tmp";

/// Fallback skill slug used when neither frontmatter nor URL provides a usable name.
pub const DEFAULT_REMOTE_SKILL_NAME: &str = "remote-skill";

/// Fallback Tier 0 description when an imported skill omits frontmatter `description` and body headings.
pub const DEFAULT_MANAGED_SKILL_DESC: &str = "Managed .agents skill definition";

/// Maximum accepted character length for a sanitized `.agents` skill folder name.
pub const MAX_SKILL_NAME_LEN: usize = 64;

/// Maximum characters included in `SkillNameConflict::incoming_content_preview`.
pub const SKILL_CONFLICT_PREVIEW_CHARS: usize = 280;

/// Maximum byte size accepted for a single fetched `SKILL.md` payload (`2 MiB`).
pub const SKILL_MAX_FETCH_BYTES: usize = 2 * 1024 * 1024;

/// Maximum HTTP 3xx redirects followed when fetching a remote skill URL.
pub const SKILL_HTTP_MAX_REDIRECTS: usize = 8;

/// HTTP connect timeout in milliseconds for remote skill fetching.
pub const SKILL_HTTP_CONNECT_TIMEOUT_MS: u64 = 10_000;

/// Overall HTTP request timeout in milliseconds for remote skill fetching.
pub const SKILL_HTTP_TIMEOUT_MS: u64 = 25_000;

/// Maximum numeric collision suffix attempts (`<name>-2` .. `<name>-9999`).
pub const SKILL_MAX_RENAME_ATTEMPTS: usize = 9_999;

/// Error returned when a configured skill URL is empty or lacks an `http://` or `https://` scheme.
pub const ERR_SKILL_INVALID_URL: &str = "skill URL must start with http:// or https://";

/// Error returned when a skill name is empty or attempts directory traversal.
pub const ERR_SKILL_INVALID_NAME: &str =
    "invalid skill name (must be a safe .agents slug without path separators)";

/// Error returned when a fetched remote response is empty or whitespace-only.
pub const ERR_SKILL_EMPTY_CONTENT: &str = "fetched skill document is empty";

/// Error returned when a fetched remote response appears to be an HTML error or login page instead of Markdown.
pub const ERR_SKILL_HTML_CONTENT: &str =
    "fetched URL returned an HTML page instead of a SKILL.md Markdown document";

/// Error returned when a fetched remote payload exceeds `SKILL_MAX_FETCH_BYTES`.
pub const ERR_SKILL_TOO_LARGE: &str = "fetched skill document exceeds maximum allowed size";

/// Error returned when remote redirect following exceeds `SKILL_HTTP_MAX_REDIRECTS` or detects a loop.
pub const ERR_SKILL_TOO_MANY_REDIRECTS: &str =
    "skill URL exceeded maximum HTTP redirects or formed a redirect loop";

/// Error returned when re-fetching a skill that has no recorded `source_url`.
pub const ERR_SKILL_NO_SOURCE_URL: &str = "skill has no configured source URL for re-fetching";

/// Error returned when deleting or resolving a skill directory that does not exist on disk.
pub const ERR_SKILL_NOT_FOUND: &str = "managed skill not found in target .agents/skills scope";

/// Error returned when resolving a cross-scope duplicate while the requested kept scope does not contain `SKILL.md`.
pub const ERR_SKILL_KEEP_COPY_MISSING: &str =
    "cannot resolve duplicate because the kept .agents/skills scope does not contain SKILL.md";

/// Error returned when the user home directory cannot be resolved for global `~/.agents/skills/` operations.
pub const ERR_SKILL_HOME_UNAVAILABLE: &str =
    "user home directory is unavailable for global ~/.agents/skills scope";

/// Error returned when native filesystem/HTTP skill fetching is invoked on WebAssembly.
pub const ERR_SKILL_WASM_UNSUPPORTED: &str =
    "remote skill URL fetching requires native desktop or mobile runtime";

/// Error returned when no unique numeric suffix can be generated for auto-renaming.
pub const ERR_SKILL_RENAME_EXHAUSTED: &str =
    "unable to allocate a unique auto-renamed skill identifier";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_HTTP_REDIRECT_STATUSES: [usize; 5] = [301, 302, 303, 307, 308];
pub(crate) const SKILL_HTTP_SCHEME_PREFIX: &str = "http://";
pub(crate) const SKILL_HTTPS_SCHEME_PREFIX: &str = "https://";
pub(crate) const GITHUB_HOST_PREFIX_HTTPS: &str = "https://github.com/";
pub(crate) const GITHUB_HOST_PREFIX_HTTP: &str = "http://github.com/";
pub(crate) const GITHUB_RAW_HOST_PREFIX: &str = "https://raw.githubusercontent.com/";
pub(crate) const GITHUB_SEGMENT_BLOB: &str = "blob";
pub(crate) const GITHUB_SEGMENT_TREE: &str = "tree";
pub(crate) const GITHUB_DEFAULT_BRANCH_MAIN: &str = "main";
pub(crate) const GITHUB_DEFAULT_BRANCH_MASTER: &str = "master";
pub(crate) const GIT_SUFFIX: &str = ".git";
pub(crate) const MD_EXTENSION_SUFFIX: &str = ".md";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HEADER_USER_AGENT: &str = "User-Agent";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HEADER_ACCEPT: &str = "Accept";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_FETCH_USER_AGENT: &str = "euv-agent-skills/0.1";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_FETCH_ACCEPT: &str = "text/markdown, text/plain;q=0.9, */*;q=0.1";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CONTENT_TYPE_HTML_MARKER: &str = "text/html";
pub(crate) const HTML_MARKER_DOCTYPE: &str = "<!doctype html";
pub(crate) const HTML_MARKER_OPEN_HTML: &str = "<html";
pub(crate) const HTML_MARKER_OPEN_HEAD: &str = "<head";
pub(crate) const HTML_MARKER_OPEN_BODY: &str = "<body";
pub(crate) const HTML_MARKER_NOT_FOUND: &str = "404: not found";
pub(crate) const SKILL_TIMESTAMP_FORMAT: &str = "%Y-%m-%d %H:%M:%S";
pub(crate) const SKILL_FRONTMATTER_NAME_PREFIX: &str = "name:";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_GIT_CMD: &str = "git";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_GIT_ARG_CLONE: &str = "clone";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_GIT_ARG_DEPTH: &str = "--depth";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_GIT_ARG_ONE: &str = "1";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_GIT_ARG_QUIET: &str = "--quiet";

/// Subdirectory name storing a shallow-cloned skill repository inside its isolated temporary directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_GIT_REPO_SUBDIR: &str = "repo";

/// Allowed HTTPS URL scheme prefix for shallow Git skill fetches.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_GIT_HTTPS_PREFIX: &str = "https://";

/// Allowed HTTP URL scheme prefix for shallow Git skill fetches.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILL_GIT_HTTP_PREFIX: &str = "http://";

/// Minimum active-bit overlap required for query-routed Tier 0 skill catalog boosting.
pub(crate) const SKILL_ROUTE_MIN_OVERLAP: u16 = 1;
