/// Crisp vector icon identifiers used throughout `euv-agent` for icon-first chrome and navigation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AppIconGlyph {
    /// Left sidebar toggle glyph.
    Sidebar,
    /// Right files explorer tree toggle glyph.
    Files,
    /// Model & provider chip/CPU glyph.
    Cpu,
    /// Settings gear glyph.
    Gear,
    /// Create new thread plus glyph.
    Plus,
    /// Chat conversation bubble glyph.
    Chat,
    /// Scheduled task clock glyph.
    Clock,
    /// Terminal prompt glyph.
    Terminal,
    /// Antigravity Swarm multi-node glyph.
    Swarm,
    /// Progressive rules/skills book glyph.
    Rules,
    /// Light mode sun glyph.
    Sun,
    /// Dark mode moon glyph.
    Moon,
    /// Refresh / sync circular arrow glyph.
    Refresh,
    /// Dismiss / close cross glyph.
    Close,
    /// Drawer menu bars glyph.
    Menu,
    /// Delete trash glyph.
    Trash,
}
