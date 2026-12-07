/// Section heading for the unified `.agents` Skills URL Manager.
pub const SKILLS_MGR_TITLE: &str = "Managed .agents Skills";

/// Concise helper caption explaining unified `.agents` local and URL skill storage.
pub const SKILLS_MGR_SUBTITLE: &str =
    "Unified local & URL skills under .agents/skills/ and ~/.agents/skills/";

/// Input placeholder for pasting a raw `SKILL.md` or GitHub URL.
pub const SKILLS_URL_PLACEHOLDER: &str =
    "https://github.com/org/repo/tree/main/skills/name or raw SKILL.md URL...";

/// Button label triggering asynchronous remote URL skill fetching.
pub const SKILLS_BTN_FETCH: &str = "Fetch";

/// Button label shown while a remote skill URL fetch is in flight.
pub const SKILLS_BTN_FETCHING: &str = "Fetching…";

/// Button label refreshing the unified `.agents` skill list from disk.
pub const SKILLS_BTN_REFRESH: &str = "Refresh";

/// Scope toggle label for workspace `.agents/skills/`.
pub const SKILLS_SCOPE_BTN_WORKSPACE: &str = "Workspace (.agents)";

/// Scope toggle label for global `~/.agents/skills/`.
pub const SKILLS_SCOPE_BTN_GLOBAL: &str = "Global (~/.agents)";

/// Collision decision card title shown when an incoming URL skill matches an existing skill name.
pub const SKILLS_CONFLICT_TITLE: &str = "Skill Name Collision";

/// Collision decision card subtitle guiding the user to choose keep, overwrite, or auto-rename.
pub const SKILLS_CONFLICT_SUBTITLE: &str = "A skill with this name already exists in this .agents scope. Choose which copy to keep or auto-rename.";

/// Existing side heading inside the collision comparison card.
pub const SKILLS_CONFLICT_EXISTING_HDR: &str = "Existing";

/// Incoming side heading inside the collision comparison card.
pub const SKILLS_CONFLICT_INCOMING_HDR: &str = "Incoming";

/// Cross-scope duplicate card title when the same skill name exists in both Workspace and Global `.agents/skills/`.
pub const SKILLS_DUP_TITLE: &str = "Cross-Scope Duplicate Skill";

/// Action button keeping the Workspace `.agents/skills/` copy and deleting the Global duplicate.
pub const SKILLS_DUP_BTN_KEEP_WS: &str = "Keep Workspace";

/// Action button keeping the Global `~/.agents/skills/` copy and deleting the Workspace duplicate.
pub const SKILLS_DUP_BTN_KEEP_GLOBAL: &str = "Keep Global";

/// Action button auto-renaming the Global duplicate so both skills remain installed.
pub const SKILLS_DUP_BTN_RENAME_GLOBAL: &str = "Auto-Rename Global";

/// Compact card action button re-fetching and overwriting a URL-managed skill.
pub const SKILLS_BTN_REFETCH: &str = "Re-Fetch";

/// Compact card action button deleting a managed `.agents` skill directory.
pub const SKILLS_BTN_DELETE: &str = "Delete";

/// Compact card action button loading a discovered skill into active Tier 1 context.
pub const SKILLS_BTN_LOAD: &str = "Load";

/// Compact card action button unloading an active skill back to Tier 0 metadata.
pub const SKILLS_BTN_UNLOAD: &str = "Unload";

/// Badge text shown on skills currently active in Tier 1 context.
pub const SKILLS_BADGE_ACTIVE: &str = "Active";

/// Badge text shown on skills whose name collides across Workspace and Global `.agents` scopes.
pub const SKILLS_BADGE_DUPLICATE: &str = "Duplicate";

/// Empty state heading when no skills exist yet under `.agents/skills/` or `~/.agents/skills/`.
pub const SKILLS_EMPTY_TITLE: &str = "No .agents skills installed yet";

/// Empty state description guiding users to add a URL or author a local `.agents/skills/<name>/SKILL.md`.
pub const SKILLS_EMPTY_DESC: &str = "Paste any GitHub or raw SKILL.md URL above to auto-fetch locally, or add .agents/skills/<name>/SKILL.md.";

/// Status alert title for skill lifecycle notifications.
pub const SKILLS_NOTICE_TITLE: &str = "Skills Manager";

/// Status notice shown when the user clicks Fetch with an empty URL input.
pub const SKILLS_ERR_EMPTY_URL: &str = "Please enter an http:// or https:// skill URL first.";

/// Status notice shown on WebAssembly when attempting native disk/network skill fetch.
pub const SKILLS_ERR_WASM_FETCH: &str =
    "URL skill installation requires the native desktop or mobile runtime.";

/// Unified pill height (`28px`) matching `#146` composer toolbar specification.
pub const SKILLS_PILL_HEIGHT_PX: f32 = 28.0;

pub(crate) const SKILLS_PILL_PAD_X_PX: f32 = 10.0;

pub(crate) const SKILLS_PILL_FONT_PX: f32 = 12.0;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILLS_POLL_INTERVAL_MS: u64 = 40;

pub(crate) const SKILLS_A11Y_TOGGLE_SCOPE: &str = "Toggle target .agents install scope";

pub(crate) const SKILLS_A11Y_FETCH_URL: &str = "Fetch skill from URL";

pub(crate) const SKILLS_A11Y_REFRESH: &str = "Refresh managed .agents skills";

pub(crate) const SKILLS_A11Y_OPEN_SKILL: &str = "Open managed skill markdown";

pub(crate) const SKILLS_A11Y_KEEP_EXISTING: &str = "Keep existing skill and discard incoming";

pub(crate) const SKILLS_A11Y_OVERWRITE: &str = "Overwrite existing skill with incoming";

pub(crate) const SKILLS_A11Y_AUTORENAME: &str = "Install incoming skill with automatic rename";

pub(crate) const SKILLS_A11Y_REFETCH: &str = "Re-fetch and overwrite skill from source URL";

pub(crate) const SKILLS_A11Y_DELETE: &str = "Delete managed skill";

pub(crate) const SKILLS_A11Y_LOAD: &str = "Load skill into active context";

pub(crate) const SKILLS_A11Y_UNLOAD: &str = "Unload skill from active context";

pub(crate) const SKILLS_MSG_KEPT_EXISTING: &str = "Kept existing skill untouched.";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILLS_MSG_FETCHING_REMOTE: &str = "Fetching skill from remote URL…";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILLS_MSG_REFETCHING_REMOTE: &str = "Re-fetching and overwriting skill…";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SKILLS_MSG_WORKER_CLOSED: &str =
    "Background skill fetch worker ended unexpectedly.";
