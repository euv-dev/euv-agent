use super::*;

/// Wire transport protocol used to communicate with an external MCP server.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum McpTransportKind {
    /// Local child process communicating via newline-framed JSON-RPC 2.0 on stdin/stdout.
    #[default]
    Stdio,
    /// Remote or local HTTP endpoint accepting JSON-RPC 2.0 POST requests with JSON or SSE responses.
    Http,
}

/// Supported binary image formats detected from file magic headers.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageFormatKind {
    /// Unrecognized or unsupported binary file header.
    #[default]
    Unknown,
    /// Portable Network Graphics (`image/png`).
    Png,
    /// Joint Photographic Experts Group (`image/jpeg`).
    Jpeg,
    /// Graphics Interchange Format (`image/gif`).
    Gif,
    /// Google WebP (`image/webp`).
    Webp,
}

/// Output serialization format supported by conversation export utilities.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationExportFormat {
    /// Human-readable GitHub-flavored Markdown transcript.
    #[default]
    Markdown,
    /// Machine-readable structured JSON archive.
    Json,
}
