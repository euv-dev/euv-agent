use super::*;

/// Default `euv-ui` design scheme identifier.
pub const DEFAULT_DESIGN_SCHEME: &str = "shadcn";

/// System-following appearance mode identifier.
pub const THEME_MODE_SYSTEM: &str = "system";

/// Explicit light appearance mode identifier.
pub const THEME_MODE_LIGHT: &str = "light";

/// Default appearance mode identifier (follows host OS system appearance when unset).
pub const DEFAULT_THEME_MODE: &str = THEME_MODE_SYSTEM;

/// Explicit dark appearance mode identifier.
pub const THEME_MODE_DARK: &str = "dark";

/// Minimum desktop left sidebar width in logical pixels.
pub const MIN_SIDEBAR_WIDTH_PX: f32 = 200.0;

/// Maximum desktop left sidebar width in logical pixels.
pub const MAX_SIDEBAR_WIDTH_PX: f32 = 440.0;

/// Default desktop right Code Explorer panel width in logical pixels.
pub const DEFAULT_RIGHT_EXPLORER_WIDTH_PX: f32 = 300.0;

/// Minimum desktop right Code Explorer panel width in logical pixels.
pub const MIN_RIGHT_EXPLORER_WIDTH_PX: f32 = 220.0;

/// Maximum desktop right Code Explorer panel width in logical pixels.
pub const MAX_RIGHT_EXPLORER_WIDTH_PX: f32 = 520.0;

/// Default desktop docked Code Viewer panel width in logical pixels.
pub const DEFAULT_CODE_VIEWER_WIDTH_PX: f32 = 520.0;

/// Minimum desktop docked Code Viewer panel width in logical pixels.
pub const MIN_CODE_VIEWER_WIDTH_PX: f32 = 320.0;

/// Maximum desktop docked Code Viewer panel width in logical pixels.
pub const MAX_CODE_VIEWER_WIDTH_PX: f32 = 960.0;

/// Default maximum concurrent sub-agents permitted per session (`8`).
pub const DEFAULT_MAX_SUBAGENTS: usize = 8;

/// Minimum configurable concurrent sub-agent limit (`1`).
pub const MIN_MAX_SUBAGENTS: usize = 1;

/// Maximum configurable concurrent sub-agent limit (`32`).
pub const MAX_MAX_SUBAGENTS: usize = 32;

/// Default maximum iterative tool-calling rounds permitted per agent turn (`1_024_000`).
pub const DEFAULT_MAX_TOOL_CALLS: usize = 1_024_000;

/// Minimum configurable iterative tool-calling limit (`1`).
pub const MIN_MAX_TOOL_CALLS: usize = 1;

/// Maximum configurable iterative tool-calling limit (`10_000_000`).
pub const MAX_MAX_TOOL_CALLS: usize = 10_000_000;

/// Narrow reading lane max width in logical pixels.
pub const READING_LANE_NARROW_PX: f32 = 720.0;

/// Wide reading lane max width in logical pixels.
pub const READING_LANE_WIDE_PX: f32 = 1040.0;

/// Font scale multiplier for the `90%` preset.
pub const FONT_SCALE_90_FACTOR: f32 = 0.90;

/// Font scale multiplier for the `100%` preset.
pub const FONT_SCALE_100_FACTOR: f32 = 1.00;

/// Font scale multiplier for the `110%` preset.
pub const FONT_SCALE_110_FACTOR: f32 = 1.10;

/// Persisted user preferences filename under `~/.euv-agent/`.
pub const PREFERENCES_FILE_NAME: &str = "preferences.json";

/// Default desktop left sidebar width in logical pixels.
pub const DEFAULT_SIDEBAR_WIDTH_PX: f32 = 260.0;

/// Standard reading lane max width in logical pixels.
pub const READING_LANE_STANDARD_PX: f32 = 840.0;

/// Default flag enabling automatic context compaction when context occupancy reaches threshold.
pub const DEFAULT_AUTO_COMPACT_ENABLED: bool = true;

/// Default flag enabling automatic hiding of the top navigation bar and bottom composer dock on downward chat scroll.
pub const DEFAULT_AUTO_HIDE_CHROME_ON_SCROLL: bool = true;

/// Default context occupancy percentage threshold triggering automatic context compaction (`90%`).
pub const DEFAULT_AUTO_COMPACT_THRESHOLD_PCT: u8 = 90;

/// Minimum allowed automatic context compaction occupancy threshold percentage (`30%`).
pub const MIN_AUTO_COMPACT_THRESHOLD_PCT: u8 = 30;

/// Maximum allowed automatic context compaction occupancy threshold percentage (`95%`).
pub const MAX_AUTO_COMPACT_THRESHOLD_PCT: u8 = 95;

/// Default percentage of context window retained verbatim during compaction (`10%`).
pub const DEFAULT_AUTO_COMPACT_KEEP_RATIO_PCT: u8 = 10;

/// Minimum allowed compaction keep ratio percentage (`10%`).
pub const MIN_AUTO_COMPACT_KEEP_RATIO_PCT: u8 = 10;

/// Maximum allowed compaction keep ratio percentage (`80%`).
pub const MAX_AUTO_COMPACT_KEEP_RATIO_PCT: u8 = 80;

/// Automatic system language preference identifier.
pub const LOCALE_TAG_AUTO: &str = "auto";

/// BCP-47 language tag for English.
pub const LOCALE_TAG_EN: &str = "en";

/// BCP-47 language tag for Simplified Chinese.
pub const LOCALE_TAG_ZH_CN: &str = "zh-CN";

/// BCP-47 language tag for Traditional Chinese.
pub const LOCALE_TAG_ZH_TW: &str = "zh-TW";

/// BCP-47 language tag for Japanese.
pub const LOCALE_TAG_JA: &str = "ja";

/// BCP-47 language tag for Korean.
pub const LOCALE_TAG_KO: &str = "ko";

/// BCP-47 language tag for Spanish.
pub const LOCALE_TAG_ES: &str = "es";

/// BCP-47 language tag for French.
pub const LOCALE_TAG_FR: &str = "fr";

/// BCP-47 language tag for German.
pub const LOCALE_TAG_DE: &str = "de";

/// BCP-47 language tag for Portuguese.
pub const LOCALE_TAG_PT: &str = "pt";

/// BCP-47 language tag for Russian.
pub const LOCALE_TAG_RU: &str = "ru";

/// BCP-47 language tag for Arabic.
pub const LOCALE_TAG_AR: &str = "ar";

/// Ordered list of all 11 concrete UI locales supported with full translation catalogs.
pub const ALL_SUPPORTED_LOCALES: [AppLocale; 11] = [
    AppLocale::En,
    AppLocale::ZhCn,
    AppLocale::ZhTw,
    AppLocale::Ja,
    AppLocale::Ko,
    AppLocale::Es,
    AppLocale::Fr,
    AppLocale::De,
    AppLocale::Pt,
    AppLocale::Ru,
    AppLocale::Ar,
];

/// Ordered list of all 12 UI language picker choices (`Auto` plus all 11 concrete locales).
pub const ALL_PICKER_LOCALES: [AppLocale; 12] = [
    AppLocale::Auto,
    AppLocale::En,
    AppLocale::ZhCn,
    AppLocale::ZhTw,
    AppLocale::Ja,
    AppLocale::Ko,
    AppLocale::Es,
    AppLocale::Fr,
    AppLocale::De,
    AppLocale::Pt,
    AppLocale::Ru,
    AppLocale::Ar,
];

/// Default persisted sandbox confinement mode (`"workspace_write"`).
pub const DEFAULT_SANDBOX_MODE: &str = "workspace_write";

/// Default persisted sandbox network egress policy (`"allow_all"`).
pub const DEFAULT_SANDBOX_NETWORK: &str = "allow_all";

/// Default persisted flag requiring OS-enforced sandbox isolation (fail-closed on desktop).
pub const DEFAULT_SANDBOX_REQUIRE_OS_ISOLATION: bool = true;

/// Allowed persisted sandbox mode identifiers recognized during preference sanitization.
pub const ALLOWED_SANDBOX_MODES: [&str; 5] = [
    "read_only",
    "workspace_write",
    "restricted",
    "full_access",
    "disabled",
];

/// Default logical project name configured for matching-URL CLI hot updates.
pub const DEFAULT_HOT_UPDATE_PROJECT: &str = "euv-agent";

/// Default channel name configured for matching-URL CLI hot updates.
pub const DEFAULT_HOT_UPDATE_CHANNEL: &str = "dev";

pub(crate) const LOCALE_LOWER_ZH_TW: &str = "zh-tw";
pub(crate) const LOCALE_LOWER_ZH_HK: &str = "zh-hk";
pub(crate) const LOCALE_LOWER_ZH_MO: &str = "zh-mo";
pub(crate) const LOCALE_LOWER_ZH_HANT: &str = "zh-hant";
pub(crate) const LOCALE_LOWER_ZH_CN: &str = "zh-cn";
pub(crate) const LOCALE_LOWER_ZH_HANS: &str = "zh-hans";
pub(crate) const SANDBOX_MODE_READ_ONLY: &str = "read_only";
pub(crate) const SANDBOX_MODE_RESTRICTED: &str = "restricted";
pub(crate) const SANDBOX_NETWORK_DENY_ALL: &str = "deny_all";
