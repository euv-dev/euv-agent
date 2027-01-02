/// Canonical author label for client-side system/command status banners skipped from LLM wire history.
pub const CHAT_AUTHOR_CLIENT: &str = "Client";

/// Canonical author label for human user messages.
pub const CHAT_AUTHOR_USER: &str = "You";

/// Canonical author label for assistant replies.
pub const CHAT_AUTHOR_ASSISTANT: &str = "Assistant";

/// Opening tag for internal `<live_vision_hint>` wire blocks stripped from visible UI text.
pub(crate) const WIRE_LIVE_VISION_HINT_OPEN: &str = "<live_vision_hint>";

/// Closing tag for internal `<live_vision_hint>` wire blocks stripped from visible UI text.
pub(crate) const WIRE_LIVE_VISION_HINT_CLOSE: &str = "</live_vision_hint>";

/// Opening tag for internal `<system-reminder>` blocks stripped from visible UI text.
pub(crate) const WIRE_SYSTEM_REMINDER_OPEN: &str = "<system-reminder>";

/// Closing tag for internal `<system-reminder>` blocks stripped from visible UI text.
pub(crate) const WIRE_SYSTEM_REMINDER_CLOSE: &str = "</system-reminder>";

/// Prefix of internal remote PC prompt headers stripped from visible UI text.
pub(crate) const WIRE_REMOTE_PC_HEADER_PREFIX: &str = "[Remote PC ";

/// Prefix of internal swarm auto-continue prompt directives.
pub(crate) const WIRE_SWARM_AUTO_PREFIX: &str = "[SWARM AUTO-CONTINUE";

/// Prefix of internal autonomous goal mode directives.
pub(crate) const WIRE_GOAL_MODE_PREFIX: &str = "[AUTONOMOUS GOAL MODE";

/// Prefix of internal autonomous goal auto-audit directives.
pub(crate) const WIRE_GOAL_AUDIT_PREFIX: &str = "[GOAL AUTO-AUDIT";

/// Prefix of internal recurring loop run directives.
pub(crate) const WIRE_LOOP_RUN_PREFIX: &str = "[LOOP RUN";

/// Opening code-fence prefix for internal subagent dispatch directives.
pub(crate) const WIRE_FENCE_SUBAGENT: &str = "```subagent";

/// Opening code-fence prefix for internal agent-spawn directives.
pub(crate) const WIRE_FENCE_AGENT_SPAWN: &str = "```agent-spawn";

/// Closing markdown code-fence delimiter.
pub(crate) const WIRE_FENCE_DELIM: &str = "```";

/// Marker identifying compacted conversation handover summaries retained on the wire even when authored by `Client`.
pub(crate) const COMPACT_SUMMARY_MARKER: &str = "Conversation compacted";

/// Maximum display characters retained when deriving a thread title from the opening user prompt.
pub(crate) const DERIVED_TITLE_MAX_CHARS: usize = 48;

/// Ellipsis appended when truncating long derived thread titles.
pub(crate) const TITLE_ELLIPSIS: &str = "...";
