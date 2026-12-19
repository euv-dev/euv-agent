use super::*;

/// Formatting and parsing helpers for [`McpTransportKind`].
impl McpTransportKind {
    /// Returns the canonical lowercase label for this MCP transport kind.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"stdio"` or `"http"`.
    #[must_use]
    pub fn as_label(self) -> &'static str {
        match self {
            Self::Stdio => MCP_TRANSPORT_STDIO_LABEL,
            Self::Http => MCP_TRANSPORT_HTTP_LABEL,
        }
    }

    /// Parses a transport label or infers transport from a command or URL string.
    ///
    /// # Arguments
    ///
    /// - `&str` - Transport label such as `"stdio"`, `"http"`, or `"sse"`.
    /// - `&str` - Command executable or endpoint URL used as fallback inference signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized [`McpTransportKind`].
    #[must_use]
    pub fn from_label_or_target(label: &str, command_or_url: &str) -> Self {
        let lower_label: String = label.trim().to_ascii_lowercase();
        let lower_target: String = command_or_url.trim().to_ascii_lowercase();
        if lower_label == MCP_TRANSPORT_HTTP_LABEL
            || lower_label == MCP_TRANSPORT_SSE_ALIAS
            || lower_label == MCP_TRANSPORT_STREAMABLE_HTTP
            || lower_label == MCP_TRANSPORT_STREAMABLE_HTTP_CAMEL
            || lower_label == MCP_TRANSPORT_REMOTE
            || lower_target.starts_with(MCP_HTTP_SCHEME_PREFIX)
            || lower_target.starts_with(MCP_HTTPS_SCHEME_PREFIX)
        {
            Self::Http
        } else {
            Self::Stdio
        }
    }
}

/// Format metadata helpers for [`ImageFormatKind`].
impl ImageFormatKind {
    /// Returns the canonical MIME type for this image format.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical MIME string such as `"image/png"`.
    #[must_use]
    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Png => IMAGE_MIME_PNG,
            Self::Jpeg => IMAGE_MIME_JPEG,
            Self::Gif => IMAGE_MIME_GIF,
            Self::Webp => IMAGE_MIME_WEBP,
            Self::Unknown => IMAGE_MIME_UNKNOWN,
        }
    }

    /// Returns the canonical lowercase file extension for this image format.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Extension string without leading dot.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => IMAGE_EXT_PNG,
            Self::Jpeg => IMAGE_EXT_JPEG,
            Self::Gif => IMAGE_EXT_GIF,
            Self::Webp => IMAGE_EXT_WEBP,
            Self::Unknown => IMAGE_EXT_UNKNOWN,
        }
    }
}

/// Parsing and formatting helpers for [`ConversationExportFormat`].
impl ConversationExportFormat {
    /// Returns the file extension corresponding to this export format.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"md"` or `"json"`.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Markdown => EXPORT_EXT_MARKDOWN,
            Self::Json => EXPORT_EXT_JSON,
        }
    }

    /// Parses a user-supplied format label (`"md"`, `"markdown"`, or `"json"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw format specifier string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed export format when recognized.
    #[must_use]
    pub fn from_label(raw: &str) -> Option<Self> {
        let lower: String = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            EXPORT_EXT_MARKDOWN | EXPORT_LABEL_MARKDOWN => Some(Self::Markdown),
            EXPORT_EXT_JSON => Some(Self::Json),
            _ => None,
        }
    }
}

/// Lookup helpers for [`OmniMemoryEntry`].
impl OmniMemoryEntry {
    /// Returns `true` when `target` matches either the entry's `id` or case-insensitive `key`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate memory identifier or key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when this entry matches `target`.
    #[must_use]
    pub fn matches_id_or_key(&self, target: &str) -> bool {
        let trimmed: &str = target.trim();
        if trimmed.is_empty() {
            return false;
        }
        self.get_id() == trimmed || self.get_key().eq_ignore_ascii_case(trimmed)
    }
}

/// Builder and conversion helpers for [`McpServerSpec`].
impl McpServerSpec {
    /// Creates a `Stdio` [`McpServerSpec`] with the provided command and argument list.
    ///
    /// # Arguments
    ///
    /// - `String` - Logical MCP server name.
    /// - `String` - Executable command name or path.
    /// - `Vec<String>` - Command-line arguments passed to the child process.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured stdio MCP server specification.
    #[must_use]
    pub fn stdio(name: String, command: String, args: Vec<String>) -> Self {
        let mut spec: Self = Self::new(name, McpTransportKind::Stdio, command);
        let _: &mut Self = spec.set_args(args);
        spec
    }

    /// Creates an `Http` [`McpServerSpec`] pointing at an HTTP or HTTPS JSON-RPC endpoint URL.
    ///
    /// # Arguments
    ///
    /// - `String` - Logical MCP server name.
    /// - `String` - Endpoint URL (`http://...` or `https://...`).
    ///
    /// # Returns
    ///
    /// - `Self` - Configured HTTP MCP server specification.
    #[must_use]
    pub fn http(name: String, endpoint_url: String) -> Self {
        Self::new(name, McpTransportKind::Http, endpoint_url)
    }

    /// Converts a workspace-discovered [`DiscoveredMcpServer`] descriptor into a runnable [`McpServerSpec`].
    ///
    /// # Arguments
    ///
    /// - `&DiscoveredMcpServer` - Discovered MCP server configuration descriptor.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent connection specification ready for `McpClientManager`.
    #[must_use]
    pub fn from_discovered(discovered: &DiscoveredMcpServer) -> Self {
        let transport: McpTransportKind = McpTransportKind::from_label_or_target(
            discovered.get_transport(),
            discovered.get_command_or_url(),
        );
        let mut spec: Self = Self::new(
            discovered.get_name().clone(),
            transport,
            discovered.get_command_or_url().clone(),
        );
        let _: &mut Self = spec.set_args(discovered.get_args().clone());
        spec
    }

    /// Returns the effective timeout in milliseconds, falling back to [`DEFAULT_MCP_CLIENT_TIMEOUT_MS`] when `0`.
    ///
    /// # Returns
    ///
    /// - `u64` - Effective timeout in milliseconds.
    #[must_use]
    pub fn effective_timeout_ms(&self) -> u64 {
        let configured: u64 = self.get_timeout_ms();
        if configured == 0 {
            DEFAULT_MCP_CLIENT_TIMEOUT_MS
        } else {
            configured
        }
    }
}
