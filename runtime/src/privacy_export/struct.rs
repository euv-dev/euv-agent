use super::*;

/// Per-category counts of sensitive items scrubbed during privacy-guaranteed transcript export.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct RedactionStats {
    /// Exact matches against configured runtime secrets (vault, model keys, voice keys, peer and A2A tokens).
    #[get(type(copy))]
    pub(crate) known_secrets: usize,
    /// Redacted PEM private key blocks and headers.
    #[get(type(copy))]
    pub(crate) private_keys: usize,
    /// Redacted provider, cloud, VCS, and `euv-pair://` tokens.
    #[get(type(copy))]
    pub(crate) provider_tokens: usize,
    /// Redacted three-segment JSON Web Tokens.
    #[get(type(copy))]
    pub(crate) jwt_tokens: usize,
    /// Redacted `Authorization` / `Bearer` / `Basic` headers and sensitive key-value secret assignments.
    #[get(type(copy))]
    pub(crate) auth_secrets: usize,
    /// Redacted `user:pass@` credentials embedded inside URLs.
    #[get(type(copy))]
    pub(crate) url_credentials: usize,
    /// Redacted local OS user home directory paths rewritten to `~/...`.
    #[get(type(copy))]
    pub(crate) home_paths: usize,
    /// Redacted email addresses.
    #[get(type(copy))]
    pub(crate) emails: usize,
    /// Redacted China mobile and international telephone numbers.
    #[get(type(copy))]
    pub(crate) phone_numbers: usize,
    /// Redacted non-loopback IPv4 addresses (LAN and public).
    #[get(type(copy))]
    pub(crate) ip_addresses: usize,
    /// Redacted 18-digit China resident IDs and US Social Security Numbers.
    #[get(type(copy))]
    pub(crate) personal_ids: usize,
}

/// Non-bypassable serialized transcript payload that can only be constructed by [`export_sanitized_transcript`] after two-pass redaction and post-condition verification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SanitizedExportPayload {
    /// Final verified Markdown or JSON transcript string guaranteed free of configured secrets and private key headers.
    pub(crate) content: String,
    /// Output format produced for `content`.
    pub(crate) format: ExportFormat,
    /// Exact cumulative redaction counts across Pass 1 and Pass 2.
    pub(crate) stats: RedactionStats,
}

/// Metadata-only representation of a message attachment included in exports (raw binary and base64 bytes are structurally excluded).
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ExportAttachmentMeta {
    /// Sanitized attachment filename or display label.
    pub(crate) filename: String,
    /// Attachment MIME media type.
    pub(crate) mime_type: String,
    /// Original attachment byte size when known.
    #[get(type(copy))]
    pub(crate) byte_size: u64,
}

/// Sanitized source citation attached to an exported conversation message.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ExportCitation {
    /// Human-readable citation label or source title.
    pub(crate) label: String,
    /// Referenced citation URL or locator.
    pub(crate) url: String,
}

/// Optional per-message token usage summary recorded alongside an exported turn.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ExportTokenUsage {
    /// Prompt input tokens consumed by this turn.
    #[get(type(copy))]
    pub(crate) prompt_tokens: u64,
    /// Completion output tokens produced by this turn.
    #[get(type(copy))]
    pub(crate) completion_tokens: u64,
    /// Total combined tokens for this turn.
    #[get(type(copy))]
    pub(crate) total_tokens: u64,
}

/// Complete chronological record of a single conversation message submitted for sanitized export.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ExportMessageRecord {
    /// Stable unique message identifier.
    pub(crate) id: String,
    /// Canonical message role (`user`, `assistant`, or `system`).
    pub(crate) role: String,
    /// Visible message author label.
    pub(crate) author: String,
    /// Formatted display timestamp for this message.
    pub(crate) timestamp: String,
    /// Full Markdown body text of the message.
    pub(crate) content: String,
    /// Optional model thinking or reasoning trace associated with the message.
    #[new(skip)]
    pub(crate) reasoning: String,
    /// Chronological turn timeline preserving arrival order of reasoning, text, calls, and dynamic blocks.
    #[new(skip)]
    pub(crate) timeline: Vec<ChatTimelineSegment>,
    /// Native dynamic UI blocks mounted on this message.
    #[new(skip)]
    pub(crate) dynamic_blocks: Vec<DynamicUiBlock>,
    /// Metadata-only attachment records (raw base64/binary payloads omitted).
    #[new(skip)]
    pub(crate) attachments: Vec<ExportAttachmentMeta>,
    /// Source citations associated with this message.
    #[new(skip)]
    pub(crate) citations: Vec<ExportCitation>,
    /// Optional token usage telemetry for this message.
    #[new(skip)]
    #[get(skip)]
    pub(crate) token_usage: Option<ExportTokenUsage>,
}

/// Complete unfiltered conversation export request containing messages, timelines, tool calls, dynamic blocks, charter, metrics, and live known runtime secrets.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ConversationExportInput {
    /// Conversation thread identifier.
    pub(crate) thread_id: String,
    /// Human-readable conversation title.
    pub(crate) title: String,
    /// Formatted export timestamp string.
    pub(crate) exported_at: String,
    /// Active workspace display path or label.
    pub(crate) workspace_label: String,
    /// Ordered conversation messages in chronological arrival order.
    pub(crate) messages: Vec<ExportMessageRecord>,
    /// Detailed chronological tool, MCP, client-control, and skill call records.
    #[new(skip)]
    pub(crate) call_records: Vec<AgentCallRecord>,
    /// Optional compaction-proof Mission Charter summary for this thread.
    #[new(skip)]
    #[get(skip)]
    pub(crate) task_charter: Option<TaskCharter>,
    /// Optional cumulative coordination efficiency and reliability metrics.
    #[new(skip)]
    #[get(skip)]
    pub(crate) coordination_metrics: Option<CoordinationMetrics>,
    /// Live runtime secrets collected from vault, model profiles, voice config, peer pairing, and A2A peers for guaranteed exact scrubbing and post-condition verification.
    #[new(skip)]
    pub(crate) known_secrets: Vec<String>,
}

/// Pure-Rust deterministic privacy redactor configured with deduplicated, longest-first known runtime secrets.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PrivacyRedactor {
    /// Normalized, deduplicated runtime secrets (`len >= 6`) ordered longest-first.
    pub(crate) known_secrets: Vec<String>,
}
