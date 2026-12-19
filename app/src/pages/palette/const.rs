/// Command Palette modal title.
pub const PAL_MODAL_TITLE: &str = "Command Palette";

/// Overlay stack registration name for the Command Palette modal.
pub const SHELL_OVERLAY_PALETTE: &str = "CommandPalette";

/// Placeholder caption for the Command Palette search input.
pub const PAL_INPUT_PLACEHOLDER: &str =
    "Search views, /commands, plugins, models, or quick actions...";

/// Empty-state headline when no items match the search query.
pub const PAL_EMPTY_RESULTS: &str = "No matching commands, views, plugins, or models.";

/// Empty-state helper subtitle guiding the user on supported fuzzy search categories.
pub const PAL_EMPTY_SUB: &str =
    "Try a view name, /command, plugin toggle, model profile, or workspace action.";

/// Compact keyboard badge indicating Escape closes the palette.
pub const PAL_ESC_BADGE: &str = "ESC";

/// Footer keyboard hint caption displayed at the bottom of the Command Palette.
pub const PAL_HINT_KEYS: &str = "Fuzzy search · Click any row to execute · Esc to close";

/// Section heading for enabled plugin views.
pub const PAL_SEC_VIEWS: &str = "VIEWS";

/// Section heading for enabled plugin slash commands.
pub const PAL_SEC_COMMANDS: &str = "SLASH COMMANDS";

/// Section heading for optional plugin enable/disable toggles.
pub const PAL_SEC_PLUGINS: &str = "OPTIONAL PLUGINS";

/// Section heading for saved custom model profiles.
pub const PAL_SEC_MODELS: &str = "SAVED MODELS";

/// Section heading for quick workspace actions.
pub const PAL_SEC_ACTIONS: &str = "QUICK ACTIONS";

/// Category badge text for plugin views.
pub const PAL_PILL_VIEW: &str = "View";

/// Category badge text for slash commands.
pub const PAL_PILL_CMD: &str = "Slash";

/// Status badge text for an enabled optional plugin.
pub const PAL_PILL_PLUGIN_ON: &str = "Enabled";

/// Status badge text for a disabled optional plugin.
pub const PAL_PILL_PLUGIN_OFF: &str = "Disabled";

/// Status badge text for the currently active model profile.
pub const PAL_PILL_MODEL_ACTIVE: &str = "Active";

/// Category badge text for an inactive saved model profile.
pub const PAL_PILL_MODEL: &str = "Model";

/// Category badge text for quick workspace actions.
pub const PAL_PILL_ACTION: &str = "Action";

/// Action verb prefix for disabling an enabled optional plugin.
pub const PAL_PLUGIN_DISABLE_PREFIX: &str = "Disable";

/// Action verb prefix for enabling a disabled optional plugin.
pub const PAL_PLUGIN_ENABLE_PREFIX: &str = "Enable";

/// Quick action title creating a fresh conversation thread.
pub const PAL_ACT_NEW_THREAD: &str = "+ New Thread";

/// Quick action description for creating a new thread.
pub const PAL_ACT_NEW_THREAD_DESC: &str = "Start a clean conversation thread in Chat";

/// Quick action title toggling between Light and Dark appearance modes.
pub const PAL_ACT_TOGGLE_THEME: &str = "Toggle Light/Dark Theme";

/// Quick action description for switching Light/Dark appearance.
pub const PAL_ACT_TOGGLE_THEME_DESC: &str = "Switch Light and Dark theme live across all views";

/// Quick action title opening the Custom Models configuration modal.
pub const PAL_ACT_OPEN_MODELS: &str = "Open Models";

/// Quick action description for opening Custom Models configuration.
pub const PAL_ACT_OPEN_MODELS_DESC: &str = "Configure AI providers, presets, and API keys";

/// Quick action title opening the Deep Customization Settings modal.
pub const PAL_ACT_OPEN_SETTINGS: &str = "Open Settings";

/// Quick action description for opening the Settings customization studio.
pub const PAL_ACT_OPEN_SETTINGS_DESC: &str =
    "Customize 17 themes, density, layout, persona, and peer interop";

/// Quick action title importing the one-click sample dynamic plugin.
pub const PAL_ACT_IMPORT_SAMPLE: &str = "Import Sample Plugin";

/// Quick action description for hot-importing the sample dynamic plugin.
pub const PAL_ACT_IMPORT_SAMPLE_DESC: &str =
    "Hot-load sample.hello-wave and inspect it in Plugins Center";

pub(crate) const PAL_SPARSE_MIN_OVERLAP: u16 = 2;
pub(crate) const PAL_SPARSE_MIN_SCORE_BPS: u16 = 1_500;
pub(crate) const PAL_SPARSE_STRONG_SCORE_BPS: u16 = 3_800;
pub(crate) const PAL_LEXICAL_TIER_EXACT: u8 = 3;
pub(crate) const PAL_LEXICAL_TIER_SUBSTRING: u8 = 2;
pub(crate) const PAL_LEXICAL_TIER_SUBSEQUENCE: u8 = 1;
pub(crate) const PAL_LEXICAL_TIER_NONE: u8 = 0;
pub(crate) const PAL_BILINGUAL_TOKEN_MIN_CHARS: usize = 2;
pub(crate) const PAL_SINGLE_CANDIDATE_ID: &str = "0";
