use super::*;

/// Resolved 1:1 VS Code Modern Explorer color palette for either Light Modern or Dark Modern mode.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct VsCodeTreePalette {
    /// Sidebar surface background (`sideBar.background`).
    #[get(type(copy))]
    pub(crate) sidebar_bg: Color,
    /// Hairline section and pane divider border (`sideBar.border`).
    #[get(type(copy))]
    pub(crate) border: Color,
    /// Primary tree row and section foreground (`sideBar.foreground`).
    #[get(type(copy))]
    pub(crate) row_fg: Color,
    /// Secondary muted text and parent path foreground.
    #[get(type(copy))]
    pub(crate) muted_fg: Color,
    /// Disclosure chevron stroke color.
    #[get(type(copy))]
    pub(crate) chevron_fg: Color,
    /// Full-bleed row hover wash (`list.hoverBackground`).
    #[get(type(copy))]
    pub(crate) hover_bg: Color,
    /// Active selected row fill (`list.activeSelectionBackground`).
    #[get(type(copy))]
    pub(crate) active_bg: Color,
    /// Active selected row foreground text and icon tint (`list.activeSelectionForeground`).
    #[get(type(copy))]
    pub(crate) active_fg: Color,
    /// Active selected row focus border (`list.focusOutline`).
    #[get(type(copy))]
    pub(crate) active_border: Color,
    /// Vertical 1px tree indentation guide color (`tree.indentGuidesStroke`).
    #[get(type(copy))]
    pub(crate) indent_guide: Color,
    /// Closed directory icon stroke/fill color.
    #[get(type(copy))]
    pub(crate) folder_icon: Color,
    /// Open directory icon stroke/fill color.
    #[get(type(copy))]
    pub(crate) folder_open_icon: Color,
}
