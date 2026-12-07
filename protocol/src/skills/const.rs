/// Current schema version for persisted `.agents` URL skill source metadata.
pub const SKILL_SOURCE_REGISTRY_SCHEMA_VERSION: u32 = 1;

/// Wire identifier for the workspace `.agents/skills/` installation scope.
pub const SKILL_SCOPE_KEY_WORKSPACE: &str = "workspace_dot_agents";

/// Wire identifier for the global `~/.agents/skills/` installation scope.
pub const SKILL_SCOPE_KEY_GLOBAL: &str = "global_dot_agents";

/// Human-readable scope badge label for workspace `.agents/skills/`.
pub const SKILL_SCOPE_LABEL_WORKSPACE: &str = "Workspace";

/// Human-readable scope badge label for global `~/.agents/skills/`.
pub const SKILL_SCOPE_LABEL_GLOBAL: &str = "Global";

/// Directory hint for workspace `.agents/skills/`.
pub const SKILL_SCOPE_DIR_HINT_WORKSPACE: &str = ".agents/skills";

/// Directory hint for global `~/.agents/skills/`.
pub const SKILL_SCOPE_DIR_HINT_GLOBAL: &str = "~/.agents/skills";

/// Wire identifier for preserving the existing local skill on name collision.
pub const SKILL_RESOLUTION_KEY_KEEP: &str = "keep_existing";

/// Wire identifier for overwriting the existing skill with incoming content.
pub const SKILL_RESOLUTION_KEY_OVERWRITE: &str = "overwrite_incoming";

/// Wire identifier for resolving a skill name collision via automatic numeric suffixing.
pub const SKILL_RESOLUTION_KEY_RENAME: &str = "auto_rename";

/// Human-readable button label for keeping an existing skill on collision.
pub const SKILL_RESOLUTION_LABEL_KEEP: &str = "Keep Existing";

/// Human-readable button label for overwriting an existing skill on collision.
pub const SKILL_RESOLUTION_LABEL_OVERWRITE: &str = "Overwrite";

/// Human-readable button label for auto-renaming an incoming skill on collision.
pub const SKILL_RESOLUTION_LABEL_RENAME: &str = "Auto-Rename";

/// Source badge label for locally handcrafted `.agents/skills/` entries.
pub const SKILL_SOURCE_LABEL_LOCAL: &str = "Local";

/// Source badge label for URL-managed `.agents/skills/` entries.
pub const SKILL_SOURCE_LABEL_URL: &str = "URL";
