/// Canonical redaction placeholder for personal identifiers (resident IDs and SSNs).
pub const REDACTED_ID_MARKER: &str = "[REDACTED_ID]";
/// Canonical redaction placeholder for non-loopback IPv4 addresses.
pub const REDACTED_IP_MARKER: &str = "[REDACTED_IP]";
/// Canonical redaction placeholder for JSON Web Tokens.
pub const REDACTED_JWT_MARKER: &str = "[REDACTED_JWT]";
/// Canonical redaction placeholder for email addresses.
pub const REDACTED_EMAIL_MARKER: &str = "[REDACTED_EMAIL]";
/// Canonical redaction placeholder for telephone numbers.
pub const REDACTED_PHONE_MARKER: &str = "[REDACTED_PHONE]";
/// Canonical redaction placeholder for provider, cloud, VCS, and pairing tokens.
pub const REDACTED_TOKEN_MARKER: &str = "[REDACTED_TOKEN]";
/// Canonical redaction placeholder for known runtime secrets and key-value credentials.
pub const REDACTED_SECRET_MARKER: &str = "[REDACTED_SECRET]";
/// Canonical workspace subdirectory storing sanitized conversation exports.
pub const PRIVACY_EXPORT_DIR_NAME: &str = "exports";
/// Canonical replacement prefix for local OS user home directories.
pub const REDACTED_HOME_PATH_PREFIX: &str = "~";
/// Canonical redaction placeholder for embedded URL `user:pass` credentials.
pub const REDACTED_CREDENTIALS_MARKER: &str = "[REDACTED_CREDENTIALS]";
/// Canonical redaction placeholder for PEM private key blocks.
pub const REDACTED_PRIVATE_KEY_MARKER: &str = "[REDACTED_PRIVATE_KEY]";
/// Current JSON transcript export schema version.
pub const PRIVACY_EXPORT_SCHEMA_VERSION: u32 = 1;

/// ASCII `@` byte constant used in email and URL credential scanning.
pub(crate) const BYTE_AT: u8 = b'@';
/// ASCII `=` byte constant used in key-value secret scanning.
pub(crate) const BYTE_EQ: u8 = b'=';
/// ASCII `.` byte constant used in IPv4, JWT, and domain scanning.
pub(crate) const BYTE_DOT: u8 = b'.';
/// ASCII `-` byte constant used in token, SSN, and phone scanning.
pub(crate) const BYTE_DASH: u8 = b'-';
/// ASCII `+` byte constant used in international phone scanning.
pub(crate) const BYTE_PLUS: u8 = b'+';
/// ASCII `"` byte constant used in JSON and quoted value scanning.
pub(crate) const BYTE_QUOTE: u8 = b'"';
/// ASCII `/` byte constant used in POSIX path and URL scanning.
pub(crate) const BYTE_SLASH: u8 = b'/';
/// ASCII `'` byte constant used in single-quoted value scanning.
pub(crate) const BYTE_SQUOTE: u8 = b'\'';
/// ASCII `\` byte constant used in Windows path and JSON escape scanning.
pub(crate) const BYTE_BACKSLASH: u8 = b'\\';
/// ASCII `_` byte constant used in identifier and token boundary checks.
pub(crate) const BYTE_UNDERSCORE: u8 = b'_';
/// Delimiter bytes terminating a `euv-pair://` URI token.
pub(crate) const URI_STOP_BYTES: &[u8] = b"\"'`) ]}>,;";
/// Delimiter bytes terminating a URL authority section.
pub(crate) const URL_AUTHORITY_STOP_BYTES: &[u8] = b"/?#\"'`) ]}>,;";
/// Delimiter bytes terminating a `Bearer` or `Basic` credential value.
pub(crate) const AUTH_TOKEN_STOP_BYTES: &[u8] = b"\"'`,;)]}>";
/// Delimiter bytes terminating an unquoted key-value secret value.
pub(crate) const UNQUOTED_KV_STOP_BYTES: &[u8] = b",;&)]}>\"'`";
/// Delimiter characters terminating a local OS username path segment.
pub(crate) const USERNAME_STOP_CHARS: &[char] =
    &['/', '\\', '"', '\'', '`', ')', ']', '}', '>', ',', ';', ':'];
/// Extra ASCII punctuation bytes permitted in an email local-part.
pub(crate) const EMAIL_LOCAL_EXTRA_BYTES: &[u8] = b"._%+-";
/// Punctuation bytes that disallow an adjacent SSN boundary.
pub(crate) const SSN_FORBIDDEN_ADJ_BYTES: &[u8] = b"-_";
/// Punctuation bytes that disallow a preceding China mobile phone boundary.
pub(crate) const PHONE_PRECEDING_FORBIDDEN_BYTES: &[u8] = b".-_/";
/// Punctuation bytes that disallow an adjacent international phone start boundary.
pub(crate) const INTL_PHONE_PRECEDING_FORBIDDEN_BYTES: &[u8] = b"+-_";
/// Punctuation bytes that disallow a preceding IPv4 boundary.
pub(crate) const IPV4_PRECEDING_FORBIDDEN_BYTES: &[u8] = b"._-";
/// Markdown file extension for sanitized transcript exports.
pub(crate) const EXPORT_EXT_MD: &str = "md";
/// JSON file extension for sanitized transcript exports.
pub(crate) const EXPORT_EXT_JSON: &str = "json";
/// Canonical format label for Markdown exports.
pub(crate) const EXPORT_LABEL_MD: &str = "markdown";
/// Canonical format label for JSON exports.
pub(crate) const EXPORT_LABEL_JSON: &str = "json";
/// JSON key for the transcript export schema version.
pub(crate) const PE_JKEY_SCHEMA_VERSION: &str = "schema_version";
/// JSON key for the transcript export format label.
pub(crate) const PE_JKEY_FORMAT: &str = "format";
/// JSON key for the conversation thread identifier.
pub(crate) const PE_JKEY_THREAD_ID: &str = "thread_id";
/// JSON key for the conversation thread title.
pub(crate) const PE_JKEY_TITLE: &str = "title";
/// JSON key for the export timestamp.
pub(crate) const PE_JKEY_EXPORTED_AT: &str = "exported_at";
/// JSON key for the sanitized workspace label.
pub(crate) const PE_JKEY_WORKSPACE_LABEL: &str = "workspace_label";
/// JSON key for the total message count.
pub(crate) const PE_JKEY_MESSAGE_COUNT: &str = "message_count";
/// JSON key for the total tool call count.
pub(crate) const PE_JKEY_TOOL_CALL_COUNT: &str = "tool_call_count";
/// JSON key for the redaction statistics summary object.
pub(crate) const PE_JKEY_REDACTION_SUMMARY: &str = "redaction_summary";
/// JSON key for the total redacted item count.
pub(crate) const PE_JKEY_TOTAL: &str = "total";
/// JSON key for the Mission Charter object.
pub(crate) const PE_JKEY_TASK_CHARTER: &str = "task_charter";
/// JSON key for the coordination efficiency metrics object.
pub(crate) const PE_JKEY_COORDINATION_METRICS: &str = "coordination_metrics";
/// JSON key for the ordered messages array.
pub(crate) const PE_JKEY_MESSAGES: &str = "messages";
/// JSON key for the ordered call records array.
pub(crate) const PE_JKEY_CALL_RECORDS: &str = "call_records";
/// JSON key for a message identifier.
pub(crate) const PE_JKEY_ID: &str = "id";
/// JSON key for a message role.
pub(crate) const PE_JKEY_ROLE: &str = "role";
/// JSON key for a message author label.
pub(crate) const PE_JKEY_AUTHOR: &str = "author";
/// JSON key for a timestamp string.
pub(crate) const PE_JKEY_TIMESTAMP: &str = "timestamp";
/// JSON key for message prose content.
pub(crate) const PE_JKEY_CONTENT: &str = "content";
/// JSON key for message reasoning text.
pub(crate) const PE_JKEY_REASONING: &str = "reasoning";
/// JSON key for a message's chronological timeline segments.
pub(crate) const PE_JKEY_TIMELINE: &str = "timeline";
/// JSON key for a message's dynamic UI blocks array.
pub(crate) const PE_JKEY_DYNAMIC_BLOCKS: &str = "dynamic_blocks";
/// JSON key for a message's metadata-only attachments array.
pub(crate) const PE_JKEY_ATTACHMENTS: &str = "attachments";
/// JSON key for a message's citations array.
pub(crate) const PE_JKEY_CITATIONS: &str = "citations";
/// JSON key for a message's optional token usage object.
pub(crate) const PE_JKEY_TOKEN_USAGE: &str = "token_usage";
/// JSON key for a timeline segment discriminator.
pub(crate) const PE_JKEY_KIND: &str = "kind";
/// JSON key for reasoning segment body text.
pub(crate) const PE_JKEY_TEXT: &str = "text";
/// JSON key for text segment Markdown body.
pub(crate) const PE_JKEY_MARKDOWN: &str = "markdown";
/// JSON key for a call timeline segment correlation identifier.
pub(crate) const PE_JKEY_CALL_ID: &str = "call_id";
/// JSON key for an inline resolved tool call object in a timeline segment.
pub(crate) const PE_JKEY_CALL: &str = "call";
/// JSON key for a dynamic block timeline segment index.
pub(crate) const PE_JKEY_BLOCK_INDEX: &str = "block_index";
/// JSON key for an inline resolved dynamic UI block object in a timeline segment.
pub(crate) const PE_JKEY_BLOCK: &str = "block";
/// Timeline segment kind label for reasoning blocks.
pub(crate) const SEG_KIND_REASONING: &str = "reasoning";
/// Timeline segment kind label for Markdown text blocks.
pub(crate) const SEG_KIND_TEXT: &str = "text";
/// Timeline segment kind label for tool call cards.
pub(crate) const SEG_KIND_CALL: &str = "call";
/// Timeline segment kind label for dynamic UI blocks.
pub(crate) const SEG_KIND_DYNAMIC_BLOCK: &str = "dynamic_block";
/// Minimum character length for exact known runtime secrets enforced by the redactor.
pub(crate) const MIN_KNOWN_SECRET_LEN: usize = 6;
/// Common marker prefix indicating a value was already redacted on an earlier pass.
pub(crate) const REDACTED_MARKER_PREFIX: &str = "[REDACTED_";
/// Non-secret vault reference prefix preserved during key-value redaction.
pub(crate) const VAULT_SECRET_REF_PREFIX: &str = "{secret:";
/// Non-secret environment variable reference prefix preserved during key-value redaction.
pub(crate) const VAULT_ENV_REF_PREFIX: &str = "{env:";
/// PEM private key opening header prefix.
pub(crate) const PEM_BEGIN_PREFIX: &str = "-----BEGIN ";
/// PEM private key closing footer prefix.
pub(crate) const PEM_END_PREFIX: &str = "-----END ";
/// Substring identifying private key PEM labels (including PGP private key blocks).
pub(crate) const PEM_PRIVATE_KEY_TAG: &str = "PRIVATE KEY";
/// Trailing five-dash sentinel closing a PEM header or footer line.
pub(crate) const PEM_HEADER_CLOSER: &str = "-----";
/// Pairing URI scheme prefix redacted as a provider/peer token.
pub(crate) const EUV_PAIR_URI_PREFIX: &str = "euv-pair://";
/// URL scheme-authority separator.
pub(crate) const URL_SCHEME_SEP: &str = "://";
/// Standard JWT base64url header prefix (`{"...`).
pub(crate) const JWT_SEGMENT_PREFIX: &str = "eyJ";
/// macOS user home directory path prefix.
pub(crate) const MACOS_USERS_PREFIX: &str = "/Users/";
/// Linux user home directory path prefix.
pub(crate) const LINUX_HOME_PREFIX: &str = "/home/";
/// Windows `Users\` path segment after a drive root.
pub(crate) const WINDOWS_USERS_BACKSLASH: &str = ":\\Users\\";
/// Windows `Users\\` JSON-escaped path segment after a drive root.
pub(crate) const WINDOWS_USERS_ESCAPED: &str = ":\\\\Users\\\\";
/// Windows `Users/` forward-slash path segment after a drive root.
pub(crate) const WINDOWS_USERS_SLASH: &str = ":/Users/";
/// Case-insensitive HTTP Bearer authentication scheme prefix.
pub(crate) const AUTH_SCHEME_BEARER: &str = "bearer";
/// Case-insensitive HTTP Basic authentication scheme prefix.
pub(crate) const AUTH_SCHEME_BASIC: &str = "basic";
/// Lowercase HTTP Authorization header name.
pub(crate) const AUTH_HEADER_NAME: &str = "authorization";
/// Double-backslash JSON-escaped Windows path separator.
pub(crate) const ESCAPED_BACKSLASH: &str = "\\\\";
/// Markdown label for Mission Charter hard constraints.
pub(crate) const MD_LABEL_HARD_CONSTRAINTS: &str = "- **Hard Constraints:**";
/// Markdown label for Mission Charter milestones.
pub(crate) const MD_LABEL_MILESTONES: &str = "- **Milestones:**";
/// Markdown label for Mission Charter settled decisions.
pub(crate) const MD_LABEL_DECISIONS: &str = "- **Decisions Made:**";
/// Markdown label for Mission Charter verified blackboard facts.
pub(crate) const MD_LABEL_VERIFIED_FACTS: &str = "- **Verified Facts:**";
/// Markdown label for message citations list.
pub(crate) const MD_LABEL_CITATIONS: &str = "**Citations:**";
/// Markdown label for tool call JSON input block.
pub(crate) const MD_LABEL_CALL_INPUT: &str = "- **Input:**";
/// Markdown label for tool call output block.
pub(crate) const MD_LABEL_CALL_OUTPUT: &str = "- **Output:**";
/// Lowercase literal `"null"` exempted as a non-secret key-value literal.
pub(crate) const LITERAL_NULL: &str = "null";
/// Lowercase literal `"true"` exempted as a non-secret key-value literal.
pub(crate) const LITERAL_TRUE: &str = "true";
/// Lowercase literal `"false"` exempted as a non-secret key-value literal.
pub(crate) const LITERAL_FALSE: &str = "false";
/// Lowercase literal `"none"` exempted as a non-secret key-value literal.
pub(crate) const LITERAL_NONE: &str = "none";
/// Lowercase literal `"empty"` exempted as a non-secret key-value literal.
pub(crate) const LITERAL_EMPTY: &str = "empty";
/// JSON-escaped newline sequence handled during Pass 2 whole-document scrubbing.
pub(crate) const ESCAPED_NEWLINE: &str = "\\n";
/// JSON-escaped double quote sequence handled during Pass 2 whole-document scrubbing.
pub(crate) const ESCAPED_QUOTE: &str = "\\\"";
/// Markdown section header for the Mission Charter summary.
pub(crate) const MD_SECTION_CHARTER: &str = "## Mission Charter";
/// Markdown section header for coordination metrics.
pub(crate) const MD_SECTION_METRICS: &str = "## Coordination Metrics";
/// Markdown section header for the chronological conversation transcript.
pub(crate) const MD_SECTION_TRANSCRIPT: &str = "## Conversation Transcript";
/// Markdown section header for unattached tool call records.
pub(crate) const MD_SECTION_EXTRA_CALLS: &str = "## Additional Tool Calls";
/// Markdown collapsible `<details>` opening tag.
pub(crate) const MD_DETAILS_OPEN: &str = "<details>";
/// Markdown collapsible `</details>` closing tag.
pub(crate) const MD_DETAILS_CLOSE: &str = "</details>";
/// Markdown collapsible summary line for reasoning traces.
pub(crate) const MD_SUMMARY_REASONING: &str = "<summary>Thinking / Reasoning</summary>";
/// Markdown JSON code fence opening line.
pub(crate) const MD_FENCE_JSON: &str = "```json";
/// Markdown plain text code fence opening line.
pub(crate) const MD_FENCE_TEXT: &str = "```text";
/// Markdown code fence closing line.
pub(crate) const MD_FENCE_CLOSE: &str = "```";
/// Fallback label when a thread title is empty.
pub(crate) const PE_DEFAULT_TITLE: &str = "Untitled Conversation";
/// Fallback label when no items were redacted in the summary string.
pub(crate) const REDACTION_NONE_SUMMARY: &str = "0 items redacted";
/// Fallback filename stem when a caller passes an empty or non-ASCII stem.
pub(crate) const DEFAULT_FILENAME_STEM: &str = "conversation-export";
/// Temporary file suffix used during atomic write-and-rename export persistence.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const EXPORT_TMP_SUFFIX: &str = ".tmp";
/// Post-condition failure message when a PEM private key header remains in rendered output.
pub(crate) const ERR_POSTCONDITION_PEM_REMAINED: &str =
    "privacy post-condition failed: PEM private key header remained in output";
/// Diagnostic returned when serializing redacted Engram export records fails.
pub(crate) const ERR_ENGRAM_PACK_SERIALIZE: &str =
    "failed to serialize redacted engram knowledge pack";
/// Ordered `(prefix, min_suffix_len, allow_dash)` table of provider, cloud, and VCS token prefixes.
pub(crate) const PROVIDER_TOKEN_RULES: &[(&str, usize, bool)] = &[
    ("github_pat_", 16, false),
    ("sk-proj-", 10, true),
    ("sk-ant-", 10, true),
    ("sk-live-", 10, true),
    ("sk-test-", 10, true),
    ("sk-or-", 10, true),
    ("glpat-", 12, true),
    ("xoxb-", 10, true),
    ("xoxa-", 10, true),
    ("xoxp-", 10, true),
    ("xoxr-", 10, true),
    ("xoxs-", 10, true),
    ("AIza", 20, true),
    ("ghp_", 16, false),
    ("gho_", 16, false),
    ("ghu_", 16, false),
    ("ghs_", 16, false),
    ("ghr_", 16, false),
    ("hf_", 16, false),
    ("npm_", 16, false),
    ("sk-", 16, true),
];
/// Exact 4-character AWS IAM access key prefixes requiring 16 uppercase alphanumeric characters.
pub(crate) const AWS_ACCESS_KEY_PREFIXES: &[&str] = &["AKIA", "ASIA"];
/// Lowercase key names whose assigned values are redacted as secrets while preserving the key name.
pub(crate) const SENSITIVE_KV_KEYS: &[&str] = &[
    "webhook_secret",
    "webhook-secret",
    "client_secret",
    "client-secret",
    "refresh_token",
    "refresh-token",
    "pairing_token",
    "pairing-token",
    "session_token",
    "session-token",
    "access_token",
    "access-token",
    "bearer_token",
    "bearer-token",
    "private_key",
    "private-key",
    "secret_key",
    "secret-key",
    "auth_token",
    "auth-token",
    "x-api-key",
    "x_api_key",
    "password",
    "api_key",
    "api-key",
    "apikey",
    "passwd",
];
/// Human-readable labels paired with [`RedactionStats`] categories for summary formatting.
pub(crate) const STAT_LABELS: &[&str] = &[
    "known_secrets",
    "private_keys",
    "provider_tokens",
    "jwt_tokens",
    "auth_secrets",
    "url_credentials",
    "home_paths",
    "emails",
    "phone_numbers",
    "ip_addresses",
    "personal_ids",
];
