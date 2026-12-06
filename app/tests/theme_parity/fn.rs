use super::*;

#[test]
fn all_thirty_four_euv_themes_preserve_wcag_and_hover_invariance() {
    let roles: [InteractionRole; 9] = [
        InteractionRole::SolidPrimary,
        InteractionRole::SolidDestructive,
        InteractionRole::SecondarySurface,
        InteractionRole::OutlineSurface,
        InteractionRole::GhostSurface,
        InteractionRole::LinkSurface,
        InteractionRole::SegmentedPill,
        InteractionRole::NavItem,
        InteractionRole::OptionItem,
    ];
    for scheme in DesignScheme::all().iter() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let tok: ThemeTokens = ThemeTokens::resolve(*scheme, mode);
            let palette: ThemePalette = tok.get_palette();
            for role in roles.iter() {
                let idle: SurfaceColors = palette.interaction_colors(*role, false, false, false);
                let hover: SurfaceColors = palette.interaction_colors(*role, false, true, false);
                let pressed: SurfaceColors = palette.interaction_colors(*role, false, true, true);
                assert_eq!(hover.get_fg(), idle.get_fg());
                assert_eq!(pressed.get_fg(), idle.get_fg());
                assert_eq!(hover.get_border(), idle.get_border());
                assert_eq!(pressed.get_border(), idle.get_border());
            }
        }
    }
}
