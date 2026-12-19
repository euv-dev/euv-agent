/// Default maximum number of ranked evidence citations returned per DeepSearch query.
pub const DEFAULT_DEEPSEARCH_MAX_RESULTS: usize = 12;

/// Maximum number of workspace files scanned per DeepSearch pass for deterministic latency.
pub const DEEPSEARCH_MAX_FILES_SCANNED: usize = 500;

/// Maximum text file byte size scanned during DeepSearch (512 KiB).
pub const DEEPSEARCH_MAX_FILE_BYTES: u64 = 524_288;

/// Maximum display character length of a single evidence snippet cell.
pub const DEEPSEARCH_SNIPPET_MAX_CHARS: usize = 140;

pub(crate) const DEEPSEARCH_NAME: &str = "Multi-Source DeepSearch";
pub(crate) const DEEPSEARCH_DESC: &str = "Multi-file workspace DeepSearch with deduplication, relevance scoring, and structured evidence synthesis.";
pub(crate) const DEEPSEARCH_ICON: &str = "compass";
pub(crate) const DEEPSEARCH_VIEW_TITLE: &str = "DeepSearch";
pub(crate) const CMD_DEEPSEARCH: &str = "/deepsearch";
pub(crate) const CMD_DS_ALIAS: &str = "/ds";
pub(crate) const CMD_DEEPSEARCH_USAGE: &str = "/deepsearch <query>";
pub(crate) const CMD_DEEPSEARCH_DESC: &str = "Run multi-file workspace search, deduplicate matches, score relevance, and synthesize evidence.";
pub(crate) const TOOL_DEEPSEARCH_WORKSPACE: &str = "deepsearch_workspace";
pub(crate) const TOOL_DEEPSEARCH_WORKSPACE_DESC: &str = "Perform multi-file workspace search with deduplication, relevance scoring, and ranked evidence citations.";
pub(crate) const SCHEMA_DEEPSEARCH_WORKSPACE: &str = r#"{"type":"object","properties":{"query":{"type":"string"},"max_results":{"type":"integer"}},"required":["query"]}"#;
pub(crate) const JSON_KEY_DS_QUERY: &str = "query";
pub(crate) const JSON_KEY_DS_MAX_RESULTS: &str = "max_results";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKIPPED_DIR_NAMES: [&str; 9] = [
    ".git",
    "target",
    "node_modules",
    ".next",
    "dist",
    "build",
    ".idea",
    ".vscode",
    "__pycache__",
];
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SYMBOL_BOOST_MARKERS: [&str; 9] = [
    "fn ", "struct ", "trait ", "enum ", "impl ", "pub ", "class ", "def ", "export ",
];
pub(crate) const CALLOUT_DEEPSEARCH_TITLE: &str = "DeepSearch Evidence Synthesis";
pub(crate) const METRIC_DEEPSEARCH_TITLE: &str = "DeepSearch Telemetry";
pub(crate) const TABLE_DEEPSEARCH_TITLE: &str = "Ranked Evidence Citations";
pub(crate) const LABEL_FILES_SCANNED: &str = "Files Scanned";
pub(crate) const LABEL_DEDUP_HITS: &str = "Evidence Hits";
pub(crate) const LABEL_TOP_SCORE: &str = "Top Score";
pub(crate) const LABEL_QUERY_TERMS: &str = "Query Terms";
pub(crate) const DELTA_WORKSPACE: &str = "Workspace";
pub(crate) const DELTA_DEDUPED: &str = "Deduplicated";
pub(crate) const DELTA_RELEVANCE: &str = "Relevance";
pub(crate) const DELTA_TOKENS: &str = "Terms";
pub(crate) const COL_RANK: &str = "Rank";
pub(crate) const COL_SCORE: &str = "Score";
pub(crate) const COL_LOCATION: &str = "Location";
pub(crate) const COL_EVIDENCE: &str = "Evidence";
pub(crate) const WASM_DEEPSEARCH_FALLBACK_NOTE: &str = "WebAssembly runtime active: filesystem traversal unavailable; synthesized workspace context summary.";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PATH_SEPARATOR: &str = "/";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ELLIPSIS_SUFFIX: &str = "...";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DEEPSEARCH_COARSE_MIN_OVERLAP: u16 = 1;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DEEPSEARCH_COARSE_MIN_CANDIDATES: usize = 32;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DEEPSEARCH_COARSE_MULTIPLIER: usize = 8;
