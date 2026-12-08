use super::*;

/// Structured output returned by `web_fetch` after following redirects and converting HTML to clean Markdown.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct WebFetchResult {
    /// Final resolved HTTP or HTTPS URL after following redirects.
    pub(crate) url: String,
    /// Final HTTP status code returned by the origin server.
    #[get(type(copy))]
    pub(crate) status_code: u16,
    /// Origin `Content-Type` header value.
    pub(crate) content_type: String,
    /// Extracted HTML `<title>` text (empty for non-HTML responses).
    pub(crate) title: String,
    /// Extracted readable Markdown or plain text body bounded to `max_chars`.
    pub(crate) markdown: String,
    /// `true` when the extracted content was truncated to fit `max_chars`.
    #[get(type(copy))]
    pub(crate) truncated: bool,
    /// Number of HTTP redirects followed before reaching the final response.
    #[get(type(copy))]
    pub(crate) redirect_count: usize,
}

/// Single search result entry returned by `web_search`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct WebSearchHit {
    /// Human-readable result page title.
    pub(crate) title: String,
    /// Resolved target URL for the search result.
    pub(crate) url: String,
    /// Concise text snippet summarizing the page.
    pub(crate) snippet: String,
}

/// Single file entry parsed from `git status --porcelain=v1`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct GitStatusEntry {
    /// Single-character Git index (staged) status code.
    pub(crate) index_status: String,
    /// Single-character Git worktree (unstaged) status code.
    pub(crate) worktree_status: String,
    /// Repository-relative file path.
    pub(crate) path: String,
}

/// Structured read-only snapshot of Git repository branch and working tree status.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct GitStatusSnapshot {
    /// Active branch summary reported by `git status -b`.
    pub(crate) branch: String,
    /// `true` when the repository has zero modified, staged, or untracked entries.
    #[get(type(copy))]
    pub(crate) clean: bool,
    /// Ordered list of changed or untracked repository paths.
    pub(crate) entries: Vec<GitStatusEntry>,
}

/// Single commit record parsed from `git log`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct GitLogEntry {
    /// Full 40-character commit SHA.
    pub(crate) commit_hash: String,
    /// Abbreviated commit SHA.
    pub(crate) short_hash: String,
    /// Commit author display name.
    pub(crate) author: String,
    /// Commit author ISO-8601 timestamp.
    pub(crate) date: String,
    /// Single-line commit subject message.
    pub(crate) subject: String,
}

/// Binary metadata and optional bounded base64 data URI produced by `inspect_image`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ImageInspectionResult {
    /// Workspace-relative image path inspected.
    pub(crate) path: String,
    /// Detected image container format.
    #[get(type(copy))]
    pub(crate) format: ImageFormatKind,
    /// Canonical MIME type corresponding to `format`.
    pub(crate) mime_type: String,
    /// Image width in pixels parsed from binary headers.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Image height in pixels parsed from binary headers.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// File length in bytes on disk.
    #[get(type(copy))]
    pub(crate) byte_size: u64,
    /// Optional bounded `data:<mime>;base64,...` URI for multimodal vision (empty if omitted or oversized).
    #[new(skip)]
    pub(crate) data_uri: String,
}

/// Persistent cross-session long-term memory entry stored in `~/.euv-agent/memory.json`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct OmniMemoryEntry {
    /// Stable unique memory entry identifier.
    pub(crate) id: String,
    /// Logical lookup key (unique upsert key for semantic notes).
    pub(crate) key: String,
    /// Stored long-term memory content body.
    pub(crate) content: String,
    /// Normalized search and categorization tags.
    pub(crate) tags: Vec<String>,
    /// Creation timestamp string.
    pub(crate) created_at: String,
    /// Most recent update timestamp string.
    pub(crate) updated_at: String,
}

/// Ranked memory search result pairing an [`OmniMemoryEntry`] with its BM25 relevance score.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct OmniMemorySearchHit {
    /// Matched long-term memory record.
    pub(crate) entry: OmniMemoryEntry,
    /// Computed BM25 relevance score (higher is more relevant).
    #[get(type(copy))]
    pub(crate) score: f64,
}

/// Full connection specification for invoking an external MCP server via stdio or HTTP JSON-RPC 2.0.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct McpServerSpec {
    /// Human-readable unique MCP server identifier.
    pub(crate) name: String,
    /// Transport protocol (`Stdio` or `Http`).
    #[get(type(copy))]
    pub(crate) transport: McpTransportKind,
    /// Executable command path (for `Stdio`) or HTTP(S) endpoint URL (for `Http`).
    pub(crate) command_or_url: String,
    /// Optional command-line arguments passed when spawning a `Stdio` MCP server.
    #[new(skip)]
    pub(crate) args: Vec<String>,
    /// Optional environment variables passed to a `Stdio` MCP child process.
    #[new(skip)]
    pub(crate) env: BTreeMap<String, String>,
    /// Optional HTTP request headers sent to an `Http` MCP server.
    #[new(skip)]
    pub(crate) headers: BTreeMap<String, String>,
    /// Optional request timeout in milliseconds (`0` uses [`DEFAULT_MCP_CLIENT_TIMEOUT_MS`]).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) timeout_ms: u64,
}

/// Metadata for a single tool discovered from a live MCP server via `tools/list`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct McpDiscoveredTool {
    /// Name of the MCP server exposing this tool.
    pub(crate) server_name: String,
    /// Tool function identifier declared by the MCP server.
    pub(crate) name: String,
    /// Human-readable description provided by the MCP server.
    pub(crate) description: String,
    /// Serialized JSON Schema object string describing accepted `arguments`.
    pub(crate) input_schema_json: String,
}
