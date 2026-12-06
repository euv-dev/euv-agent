/// Overlay modal view identifier contributed by `builtin.command_palette`.
pub const VIEW_ID_BUILTIN_COMMAND_PALETTE_MODAL: &str = "builtin.command_palette.modal";

/// Header trigger widget view identifier contributed by `builtin.command_palette`.
pub const VIEW_ID_BUILTIN_COMMAND_PALETTE_HEADER: &str = "builtin.command_palette.header";

pub(crate) const PALETTE_NAME: &str = "Command Palette";

pub(crate) const PALETTE_DESC: &str = "Unified Cmd+K fuzzy command palette searching across all enabled plugins, views, models, and files.";

pub(crate) const PALETTE_ICON: &str = "search";

pub(crate) const PALETTE_MODAL_TITLE: &str = "Command Palette";

pub(crate) const PALETTE_HEADER_TITLE: &str = "Search (Cmd+K)";

pub(crate) const CMD_PALETTE: &str = "/palette";

pub(crate) const CMD_PALETTE_USAGE: &str = "/palette [query]";

pub(crate) const CMD_PALETTE_DESC: &str =
    "Open the unified Cmd+K fuzzy palette for commands, views, models, and files.";

pub(crate) const CALLOUT_PALETTE_TITLE: &str = "Command Palette";

pub(crate) const PALETTE_DEFAULT_HINT: &str =
    "Fuzzy search active across all enabled plugins, views, models, and workspace files.";
