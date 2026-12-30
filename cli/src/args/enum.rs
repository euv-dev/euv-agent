use super::*;

/// Output presentation format controlling terminal rendering and machine-readable JSON streams.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum CliOutputFormat {
    /// Human-readable terminal output with optional ANSI colors.
    #[default]
    Human,
    /// Single structured JSON document emitted to stdout on command completion.
    Json,
    /// Strict one-JSON-object-per-line NDJSON stream of [`SessionEvent`] frames.
    StreamJson,
}

/// Subcommands supported beneath `euv-agent-cli threads`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ThreadsSubcommand {
    /// List all persisted conversation threads.
    #[default]
    List,
    /// Display detailed metadata and messages for a specific thread.
    Show {
        /// Target conversation thread identifier.
        thread_id: String,
    },
    /// Create and activate a new conversation thread.
    New {
        /// Optional human-readable title for the newly created thread.
        title: Option<String>,
    },
    /// Delete a persisted conversation thread and its child sub-agents.
    Delete {
        /// Target conversation thread identifier to delete.
        thread_id: String,
    },
    /// Export a privacy-sanitized conversation transcript.
    Export {
        /// Optional thread identifier (defaults to active thread when omitted).
        thread_id: Option<String>,
        /// Output transcript format (`markdown` or `json`).
        format: String,
    },
}

/// Subcommands supported beneath `euv-agent-cli models`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ModelsSubcommand {
    /// Display categorized Local and Remote model profiles with zero secrets.
    #[default]
    List,
    /// Select an active local model profile by ID, model ID, or name.
    Use {
        /// Local model profile identifier or query string.
        profile_id: String,
    },
    /// Select a sanitized remote model profile hosted on a paired PC.
    UseRemote {
        /// Paired remote PC device identifier.
        peer_id: String,
        /// Remote model profile identifier advertised by that peer.
        profile_id: String,
    },
    /// Add or update a local model provider profile (redacting secrets into the local vault).
    Add {
        /// Upstream provider base URL (`http://` or `https://`).
        base_url: String,
        /// Upstream model identifier.
        model_id: String,
        /// Raw API key or `{env:...}` reference (stored in local vault; never printed).
        api_key: String,
        /// Optional wire protocol dialect (`openai_chat`, `openai_responses`, `anthropic_messages`, `gemini_generate_content`).
        wire_api: Option<String>,
    },
    /// Remove a configured local model profile by identifier.
    Remove {
        /// Local model profile identifier to remove.
        profile_id: String,
    },
    /// Revalidate cached remote host model catalogs using HTTP `If-None-Match` ETags.
    RefreshRemote,
}

/// Subcommands supported beneath `euv-agent-cli peers`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum PeersSubcommand {
    /// List all paired remote PC peers (redacting pairing tokens).
    #[default]
    List,
    /// Pair and authenticate with a remote host PC using a pairing URI (`euv-agent://pair?...`).
    Pair {
        /// Scanned or copied remote pairing URI.
        uri: String,
    },
    /// Activate an existing paired remote PC peer by identifier.
    Connect {
        /// Paired remote PC device identifier.
        peer_id: String,
    },
    /// Disconnect the active paired remote PC and revoke any active ephemeral leases.
    Disconnect,
    /// List cached sanitized remote models for a paired peer.
    Models {
        /// Optional paired peer identifier (defaults to active peer when omitted).
        peer_id: Option<String>,
    },
    /// Revoke any active RAM-only ephemeral model forwarding lease on the active thread.
    RevokeLease,
}

/// Subcommands supported beneath `euv-agent-cli approvals`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ApprovalsSubcommand {
    /// List all pending tool approvals awaiting confirmation.
    #[default]
    List,
    /// Approve and execute a pending tool approval request.
    Approve {
        /// Pending approval identifier (`apr-...`).
        approval_id: String,
        /// When `true`, performs a one-shot unrestricted sandbox escalation strictly for this call.
        bypass_sandbox: bool,
    },
    /// Deny a pending tool approval request.
    Deny {
        /// Pending approval identifier (`apr-...`).
        approval_id: String,
    },
}

/// Subcommands supported beneath `euv-agent-cli sandbox`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum SandboxSubcommand {
    /// Inspect active sandbox policy, host isolation backend, and counters.
    #[default]
    Status,
    /// Update the persisted sandbox confinement mode.
    Set {
        /// Target sandbox mode string (`read_only`, `workspace_write`, `restricted`, `full_access`, `disabled`).
        mode: String,
    },
}

/// Subcommands supported beneath `euv-agent-cli plugins`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum PluginsSubcommand {
    /// List all registered microkernel plugins and their enabled/locked status.
    #[default]
    List,
    /// Enable a registered plugin by identifier.
    Enable {
        /// Stable plugin identifier (for example `"builtin.voice"`).
        plugin_id: String,
    },
    /// Disable a non-locked registered plugin by identifier.
    Disable {
        /// Stable plugin identifier (for example `"builtin.voice"`).
        plugin_id: String,
    },
}

/// Subcommands supported beneath `euv-agent-cli mcp`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum McpSubcommand {
    /// List all discovered local MCP servers.
    List,
    /// Display MCP discovery status and configured endpoints.
    #[default]
    Status,
}

/// Top-level command selected by parsed [`CliArgs`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum CliCommand {
    /// Default interactive terminal REPL loop.
    #[default]
    Chat,
    /// Execute a single prompt turn (from inline argument or stdin) and exit.
    Run {
        /// Optional inline prompt string.
        prompt: Option<String>,
        /// When `true`, reads the prompt text from standard input.
        stdin: bool,
    },
    /// Launch a headless local remote-peer bridge host daemon.
    Host {
        /// Optional TCP bind address override (for example `"127.0.0.1:47890"`).
        bind_addr: Option<String>,
        /// Optional explicit pairing bearer token override.
        token: Option<String>,
        /// When `true`, renders a scannable Unicode ASCII QR code for pairing.
        show_qr: bool,
    },
    /// Conversation thread management subcommands.
    Threads(ThreadsSubcommand),
    /// Local and remote model management subcommands.
    Models(ModelsSubcommand),
    /// Remote peer pairing and lease management subcommands.
    Peers(PeersSubcommand),
    /// Pending tool approval inspection and resolution subcommands.
    Approvals(ApprovalsSubcommand),
    /// Sandbox posture inspection and update subcommands.
    Sandbox(SandboxSubcommand),
    /// Microkernel plugin listing and enable/disable subcommands.
    Plugins(PluginsSubcommand),
    /// Discovered local MCP server inspection subcommands.
    Mcp(McpSubcommand),
    /// Print active session status snapshot.
    Status,
    /// Print CLI package version.
    Version,
    /// Print CLI usage and help text.
    Help,
}
