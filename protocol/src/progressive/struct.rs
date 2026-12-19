use super::*;

/// Parsed YAML frontmatter metadata extracted without retaining full document bodies.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ParsedFrontmatter {
    /// Optional declared skill or rule name.
    pub(crate) name: String,
    /// Concise Tier 0 discovery summary.
    pub(crate) description: String,
    /// Optional glob patterns activating this rule for matching files.
    pub(crate) globs: Vec<String>,
    /// Derived activation behavior from frontmatter keys.
    #[get(type(copy))]
    pub(crate) activation: RuleActivationKind,
    /// Additional raw scalar frontmatter key-value pairs.
    pub(crate) fields: BTreeMap<String, String>,
    /// Remaining Markdown body after closing frontmatter fence.
    pub(crate) body: String,
}

/// Tier 0 progressive disclosure descriptor indexed at discovery time with minimal token cost.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct SkillMetadata {
    /// Stable unique identifier for this skill or rule entry.
    pub(crate) id: String,
    /// Human-readable skill or rule name.
    pub(crate) name: String,
    /// Concise discovery summary shown at Tier 0.
    pub(crate) description: String,
    /// Originating mainstream agent rule convention.
    #[get(type(copy))]
    pub(crate) vendor: AgentRuleVendor,
    /// Precedence scope (global, workspace root, or nested directory).
    #[get(type(copy))]
    pub(crate) scope: RuleScope,
    /// Canonical path to the `SKILL.md` or rule markdown file.
    pub(crate) entry_path: String,
    /// Directory root used to resolve Tier 2 auxiliary resources safely.
    #[new(skip)]
    pub(crate) root_dir: String,
    /// Estimated token cost of Tier 0 metadata alone.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) estimated_meta_tokens: usize,
    /// Relative paths of Tier 2 auxiliary files discovered under the skill directory.
    #[new(skip)]
    pub(crate) resource_paths: Vec<String>,
    /// Optional file glob patterns for automatic file-scoped matching.
    #[new(skip)]
    pub(crate) globs: Vec<String>,
    /// Activation trigger policy derived from frontmatter or vendor conventions.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) activation: RuleActivationKind,
    /// Whether this skill is explicitly pinned by the user for priority description retention in the Tier 0 catalog.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) pinned: bool,
}

/// Tier 1 active skill or rule together with any lazily loaded Tier 2 resources.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct LoadedSkill {
    /// Tier 0 metadata descriptor for this loaded item.
    pub(crate) metadata: SkillMetadata,
    /// Full Tier 1 Markdown instruction body.
    pub(crate) body_markdown: String,
    /// Estimated token count of the loaded Tier 1 body and Tier 2 resources.
    #[get(type(copy))]
    pub(crate) loaded_tokens: usize,
    /// Lazily fetched Tier 2 resource contents keyed by safe relative path.
    pub(crate) loaded_resources: BTreeMap<String, String>,
}

/// Read-only descriptor of a local MCP server discovered from workspace or user agent configurations.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DiscoveredMcpServer {
    /// Configured MCP server identifier.
    pub(crate) name: String,
    /// Scope where the configuration file resides (`GlobalUser` or `WorkspaceRoot`).
    #[get(type(copy))]
    pub(crate) scope: RuleScope,
    /// Detected transport mode (`stdio`, `http`, `sse`, or `unknown`).
    pub(crate) transport: String,
    /// Executable command or remote server URL.
    pub(crate) command_or_url: String,
    /// Optional command-line arguments for stdio MCP servers.
    #[new(skip)]
    pub(crate) args: Vec<String>,
    /// Environment variable key names declared for this server (values are never retained).
    #[new(skip)]
    pub(crate) env_keys: Vec<String>,
    /// HTTP header key names declared for this server (values are never retained).
    #[new(skip)]
    #[serde(default)]
    pub(crate) header_keys: Vec<String>,
    /// Canonical source configuration path where this MCP entry was discovered.
    pub(crate) source_path: String,
    /// Whether the server entry is marked disabled in configuration.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
}

/// Compact summary of one discovered or actively loaded skill for the Chat Context Inspector.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct LoadedSkillSummary {
    /// Stable skill or rule identifier.
    pub(crate) id: String,
    /// Human-readable skill or rule display name.
    pub(crate) name: String,
    /// Concise Tier 0 discovery summary.
    pub(crate) description: String,
    /// Formatted vendor and scope source badge (for example `"AgentSkills · Workspace"`).
    pub(crate) source_label: String,
    /// Canonical filesystem path to the `SKILL.md` or rule entry document.
    pub(crate) entry_path: String,
    /// `true` when Tier 1 instructions are actively loaded into working context.
    #[get(type(copy))]
    pub(crate) active: bool,
    /// Estimated token cost (`loaded_tokens` when active, otherwise Tier 0 metadata tokens).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) estimated_tokens: usize,
    /// Number of auxiliary Tier 2 resource files discovered inside the skill directory.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) resource_count: usize,
}

/// Compact summary of one discovered or plugin-bridged MCP server and its exposed tools for the Chat Context Inspector.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct LoadedMcpSummary {
    /// Configured MCP server identifier.
    pub(crate) name: String,
    /// Transport kind (`stdio`, `http`, `sse`, or `unknown`).
    pub(crate) transport: String,
    /// Executable command or remote HTTP/SSE endpoint URL.
    pub(crate) endpoint: String,
    /// Source configuration file path or plugin bridge marker.
    pub(crate) source_path: String,
    /// `true` when the server is enabled and available for tool dispatch.
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// Sorted names of LLM-callable tools currently exposed through this MCP server.
    #[new(skip)]
    pub(crate) exposed_tools: Vec<String>,
}

/// Complete progressive rule and skill loading state guaranteeing zero built-in prompts or skills.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ProgressiveContextState {
    /// Built-in system prompts (permanently empty; client bundles zero prompts).
    pub(crate) builtin_prompts: Vec<String>,
    /// Built-in skills (permanently empty; client bundles zero skills).
    pub(crate) builtin_skills: Vec<String>,
    /// Tier 0 discovered metadata entries scanned from external workspace and user directories.
    pub(crate) discovered: Vec<SkillMetadata>,
    /// Tier 1 and Tier 2 actively loaded instructions keyed by skill identifier.
    pub(crate) active_skills: BTreeMap<String, LoadedSkill>,
    /// Aggregate estimated token footprint of all Tier 0 descriptors.
    #[get(type(copy))]
    pub(crate) total_tier0_tokens: usize,
    /// Aggregate estimated token footprint of currently loaded Tier 1 and Tier 2 bodies.
    #[get(type(copy))]
    pub(crate) total_loaded_tokens: usize,
    /// Read-only local MCP server entries discovered from standard workspace and user config files.
    #[new(skip)]
    #[serde(default)]
    pub(crate) mcp_servers: Vec<DiscoveredMcpServer>,
}

/// Persisted 30-day half-life usage decay record for a single external skill identifier.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct SkillUsageEntry {
    /// Decayed exponential usage score recorded at `last_used_epoch_secs`.
    #[get(type(copy))]
    pub(crate) score: f64,
    /// Unix UTC timestamp in seconds when this skill was most recently loaded.
    #[get(type(copy))]
    pub(crate) last_used_epoch_secs: u64,
    /// Cumulative raw number of times this skill was loaded.
    #[get(type(copy))]
    pub(crate) use_count: u64,
}

/// Persistent store (`~/.euv-agent/skill-usage.json`) tracking per-skill 30-day half-life usage scores and pinned identifiers.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct SkillUsageStore {
    /// Per-skill decayed usage records keyed by stable skill identifier.
    pub(crate) entries: BTreeMap<String, SkillUsageEntry>,
    /// Explicitly pinned skill identifiers prioritized ahead of usage-ranked skills.
    pub(crate) pinned_ids: BTreeSet<String>,
}
