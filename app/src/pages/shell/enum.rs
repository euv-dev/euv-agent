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
    /// Long-term memory brain/database glyph.
    Memory,
    /// Search / DeepSearch magnifying glass glyph.
    Search,
    /// Execution replay / audit timeline glyph.
    Replay,
    /// Plugins puzzle/module glyph.
    Plugins,
    /// Command palette glyph.
    Palette,
    /// Mandatory locked core padlock glyph.
    Lock,
    /// Sparkles / dynamic custom plugin glyph.
    Sparkles,
    /// Built-in Voice microphone glyph.
    Voice,
    /// Built-in TTS speaker and sound-wave glyph.
    Volume,
    /// Privacy-sanitized conversation export tray and arrow glyph.
    Export,
}

/// Anchored viewport edge for canonical `euv-ui` slide-over drawers.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DrawerSide {
    /// Flush against the left viewport edge, sliding in from `-width -> 0`.
    Left,
    /// Flush against the right viewport edge, sliding in from `+width -> 0`.
    Right,
}
