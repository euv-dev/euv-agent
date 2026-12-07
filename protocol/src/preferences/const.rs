/// Default `euv-ui` design scheme identifier.
pub const DEFAULT_DESIGN_SCHEME: &str = "shadcn";

/// Default light appearance mode identifier.
pub const DEFAULT_THEME_MODE: &str = "light";

/// Dark appearance mode identifier.
pub const THEME_MODE_DARK: &str = "dark";

/// Minimum desktop left sidebar width in logical pixels.
pub const MIN_SIDEBAR_WIDTH_PX: f32 = 220.0;

/// Maximum desktop left sidebar width in logical pixels.
pub const MAX_SIDEBAR_WIDTH_PX: f32 = 340.0;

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

/// Default context occupancy percentage threshold triggering automatic context compaction (`75%`).
pub const DEFAULT_AUTO_COMPACT_THRESHOLD_PCT: u8 = 75;

/// Minimum allowed automatic context compaction occupancy threshold percentage (`30%`).
pub const MIN_AUTO_COMPACT_THRESHOLD_PCT: u8 = 30;

/// Maximum allowed automatic context compaction occupancy threshold percentage (`95%`).
pub const MAX_AUTO_COMPACT_THRESHOLD_PCT: u8 = 95;

/// Default number of most recent conversation turns preserved verbatim during compaction (`8`).
pub const DEFAULT_AUTO_COMPACT_KEEP_RECENT_TURNS: usize = 8;

/// Minimum allowed recent conversation turns preserved verbatim during compaction (`2`).
pub const MIN_AUTO_COMPACT_KEEP_RECENT_TURNS: usize = 2;

/// Maximum allowed recent conversation turns preserved verbatim during compaction (`40`).
pub const MAX_AUTO_COMPACT_KEEP_RECENT_TURNS: usize = 40;

/// Default context window override token budget (`0` = auto-detect from active model).
pub const DEFAULT_CONTEXT_WINDOW_OVERRIDE_TOKENS: u64 = 0;

/// Minimum allowed non-zero context window override token budget (`4,096`).
pub const MIN_CONTEXT_WINDOW_OVERRIDE_TOKENS: u64 = 4_096;

/// Maximum allowed non-zero context window override token budget (`2,000,000`).
pub const MAX_CONTEXT_WINDOW_OVERRIDE_TOKENS: u64 = 2_000_000;
