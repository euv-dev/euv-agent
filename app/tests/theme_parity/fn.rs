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

#[test]
fn custom_design_scheme_and_custom_tone_pill_colors_resolve_cleanly() {
    assert_eq!(
        settings_scheme_label(DesignScheme::Custom(9), AppLocale::En),
        SET_SCHEME_CUSTOM
    );
    assert_eq!(
        settings_scheme_label(DesignScheme::Shadcn, AppLocale::En),
        SET_SCHEME_SHADCN
    );
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let pal: ThemePalette = tok.get_palette();
    let custom_surface: SurfaceColors = SurfaceColors::new(
        Color::rgb(24, 52, 96),
        Color::rgb(248, 250, 252),
        Color::rgb(96, 165, 250),
    );
    for tone in [
        EuvTone::Primary,
        EuvTone::Destructive,
        EuvTone::Warning,
        EuvTone::Neutral,
        EuvTone::Success,
        EuvTone::Custom(custom_surface),
    ] {
        let (s_bg, s_hov, s_fg, s_border): (Color, Color, Color, Color) =
            settings_tone_pill_colors(pal, tone);
        let (k_bg, k_hov, k_fg, k_border): (Color, Color, Color, Color) =
            skills_pill_colors(pal, tone);
        assert_ne!(s_fg, s_bg);
        assert_ne!(k_fg, k_bg);
        assert_eq!(s_hov.get_alpha(), 255);
        assert_eq!(k_hov.get_alpha(), 255);
        if matches!(tone, EuvTone::Custom(_)) {
            assert_eq!(s_bg, custom_surface.get_bg());
            assert_eq!(s_border, custom_surface.get_border());
            assert_eq!(k_bg, custom_surface.get_bg());
            assert_eq!(k_border, custom_surface.get_border());
        }
    }
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win_cfg
        .set_size(400, 240)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win_cfg).set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("create pill theme parity app");
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Dark);
    UiThemeState::provide(theme_state.clone());
    let dark_tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let a2a_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pair_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let a2a_out: Rc<Cell<NodeId>> = Rc::clone(&a2a_node_cell);
    let pair_out: Rc<Cell<NodeId>> = Rc::clone(&pair_node_cell);
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(Style::default());
        let a2a_pill: NodeId = mount_a2a_pill_btn(
            "A2A".to_string(),
            "A2A".to_string(),
            EuvTone::Custom(custom_surface),
            32.0,
            dark_tok,
            |_: &Event| {},
        );
        let pair_pill: NodeId = mount_pair_fit_pill_btn_with_border(
            "Pair".to_string(),
            "Pair".to_string(),
            EuvTone::Primary,
            dark_tok,
            true,
            |_: &Event| {},
        );
        a2a_out.set(a2a_pill);
        pair_out.set(pair_pill);
        ctx.append(root, a2a_pill);
        ctx.append(root, pair_pill);
        root
    });
    let _: FrameStats = app.step_frame().expect("dark pill frame");
    let dark_pair_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(pair_node_cell.get())
                .and_then(|node: &SceneNode| node.get_style().get_paint().background_color())
        },
        None,
    );
    theme_state.toggle_mode();
    ReactiveRuntime::flush_effects();
    let _: FrameStats = app.step_frame().expect("light pill frame");
    let light_pair_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(pair_node_cell.get())
                .and_then(|node: &SceneNode| node.get_style().get_paint().background_color())
        },
        None,
    );
    let light_a2a_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(a2a_node_cell.get())
                .and_then(|node: &SceneNode| node.get_style().get_paint().background_color())
        },
        None,
    );
    UiThemeState::clear_provided();
    assert_ne!(dark_pair_bg, light_pair_bg);
    assert_eq!(light_a2a_bg, Some(custom_surface.get_bg()));
}
