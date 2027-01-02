use super::*;

/// Draws a crisp vector icon glyph directly into `dl` inside `bounds`.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector icon identifier to draw.
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Foreground stroke and accent fill color.
pub(crate) fn draw_app_icon_glyph(
    glyph: AppIconGlyph,
    bounds: Rect,
    dl: &mut DisplayList,
    color: Color,
) {
    draw_exquisite_app_icon(glyph, bounds, dl, color);
}

/// Maps a manifest icon string key onto its corresponding vector [`AppIconGlyph`].
///
/// # Arguments
///
/// - `&str` - Lowercase icon key declared in a `PluginViewSpec` or `PluginManifest`.
///
/// # Returns
///
/// - `AppIconGlyph` - Resolved native vector icon glyph.
#[must_use]
pub(crate) fn app_icon_glyph_for_key(key: &str) -> AppIconGlyph {
    match key.trim().to_ascii_lowercase().as_str() {
        ICON_KEY_CHAT => AppIconGlyph::Chat,
        ICON_KEY_CLOCK => AppIconGlyph::Clock,
        ICON_KEY_MEMORY => AppIconGlyph::Memory,
        ICON_KEY_SEARCH => AppIconGlyph::Search,
        ICON_KEY_REPLAY => AppIconGlyph::Replay,
        ICON_KEY_RULES => AppIconGlyph::Rules,
        ICON_KEY_TERMINAL => AppIconGlyph::Terminal,
        ICON_KEY_SWARM => AppIconGlyph::Swarm,
        ICON_KEY_PLUGINS => AppIconGlyph::Plugins,
        ICON_KEY_PALETTE => AppIconGlyph::Palette,
        ICON_KEY_LOCK => AppIconGlyph::Lock,
        ICON_KEY_VOICE => AppIconGlyph::Voice,
        ICON_KEY_VOLUME => AppIconGlyph::Volume,
        ICON_KEY_EXPORT => AppIconGlyph::Export,
        _ => AppIconGlyph::Sparkles,
    }
}

/// Computes the canonical responsive slide-over drawer width in logical pixels for `viewport_width` and `side`.
///
/// # Arguments
///
/// - `f32` - Active viewport logical width in pixels.
/// - `DrawerSide` - Viewport edge anchoring the drawer (`Left` sidebar or `Right` code/files explorer).
///
/// # Returns
///
/// - `f32` - Clamped drawer width (`min(82% vw, 320px)` Mobile / `min(46% vw, 340px)` Tablet for `Left`; `min(88% vw, 420px)` for `Right`).
#[must_use]
pub(crate) fn compute_drawer_width(viewport_width: f32, side: DrawerSide) -> f32 {
    let vp_w: f32 = if viewport_width.is_finite() {
        viewport_width.max(120.0)
    } else {
        390.0
    };
    let raw_w: f32 = match side {
        DrawerSide::Left => {
            if vp_w < VIEWPORT_TABLET_MIN_PX {
                (vp_w * SHELL_DRAWER_LEFT_MOBILE_RATIO).min(SHELL_DRAWER_LEFT_MOBILE_MAX_PX)
            } else {
                (vp_w * SHELL_DRAWER_LEFT_TABLET_RATIO).min(SHELL_DRAWER_LEFT_TABLET_MAX_PX)
            }
        }
        DrawerSide::Right => (vp_w * SHELL_DRAWER_RIGHT_RATIO).min(SHELL_DRAWER_RIGHT_MAX_PX),
    };
    raw_w.max(SHELL_DRAWER_MIN_WIDTH_PX).min(vp_w)
}

/// Computes the signed off-screen horizontal translation offset in logical pixels for a slide-over drawer of width `panel_width`.
///
/// # Arguments
///
/// - `f32` - Drawer panel width in logical pixels.
/// - `DrawerSide` - Anchored drawer edge (`Left` returns `-panel_width`, `Right` returns `+panel_width`).
///
/// # Returns
///
/// - `f32` - Signed horizontal off-screen translation offset.
#[must_use]
pub(crate) fn drawer_offscreen_offset(panel_width: f32, side: DrawerSide) -> f32 {
    let clamped: f32 = if panel_width.is_finite() {
        panel_width.max(SHELL_DRAWER_MIN_WIDTH_PX)
    } else {
        SHELL_DRAWER_MIN_WIDTH_PX
    };
    match side {
        DrawerSide::Left => -clamped,
        DrawerSide::Right => clamped,
    }
}

/// Classifies whether a pointer press at `start_x` falls inside the left or right screen edge-swipe trigger zone (`<= 32px` from either edge).
///
/// # Arguments
///
/// - `f32` - Pointer press horizontal coordinate in logical pixels.
/// - `f32` - Active viewport logical width in pixels.
///
/// # Returns
///
/// - `Option<DrawerSide>` - Armed edge side when within `SHELL_SWIPE_EDGE_ZONE_PX` of either screen edge, or `None`.
#[must_use]
pub(crate) fn classify_edge_swipe_start(start_x: f32, viewport_width: f32) -> Option<DrawerSide> {
    if !start_x.is_finite() || !viewport_width.is_finite() || viewport_width <= 0.0 {
        return None;
    }
    if start_x <= SHELL_SWIPE_EDGE_ZONE_PX {
        Some(DrawerSide::Left)
    } else if start_x >= viewport_width - SHELL_SWIPE_EDGE_ZONE_PX {
        Some(DrawerSide::Right)
    } else {
        None
    }
}

/// Evaluates whether pointer delta `(dx, dy)` satisfies the horizontal swipe trigger threshold (`>= 48px` in `expected_sign` direction and `|dx| > |dy| * 1.3`).
///
/// # Arguments
///
/// - `f32` - Horizontal pointer delta (`end_x - start_x`) in logical pixels.
/// - `f32` - Vertical pointer delta (`end_y - start_y`) in logical pixels.
/// - `f32` - Required direction sign (`+1.0` for rightward swipe, `-1.0` for leftward swipe).
///
/// # Returns
///
/// - `bool` - `true` when the gesture qualifies as a clean horizontal drawer swipe.
#[must_use]
pub(crate) fn is_horizontal_swipe_trigger(dx: f32, dy: f32, expected_sign: f32) -> bool {
    if !dx.is_finite() || !dy.is_finite() || !expected_sign.is_finite() {
        return false;
    }
    let signed_dx: f32 = dx * expected_sign;
    signed_dx >= SHELL_SWIPE_TRIGGER_PX && dx.abs() > dy.abs() * SHELL_SWIPE_DIR_RATIO
}

/// Resolves canonical `euv-ui` chrome layout geometry for the active viewport and hardware safe-area insets.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size in dp.
/// - `SafeAreaInsets` - Hardware safe-area insets reported by the host OS.
/// - `bool` - Whether scroll-driven chrome auto-hide is currently active.
///
/// # Returns
///
/// - `ResolvedChromeLayout` - Complete deterministic chrome and route-stage geometry plan.
#[must_use]
pub(crate) fn resolve_workspace_chrome_layout(
    vp: Size,
    safe: SafeAreaInsets,
    chrome_hidden: bool,
) -> ResolvedChromeLayout {
    let vp_w: f32 = vp.get_width().max(240.0);
    let vp_h: f32 = vp.get_height().max(240.0);
    let is_compact: bool = vp_w < VIEWPORT_TABLET_MIN_PX;
    let metrics: ShellViewportMetrics =
        ShellViewportMetrics::new(vp_w, vp_h, safe, false, false, chrome_hidden, is_compact);
    EuvChromeLayoutPolicy::resolve(&metrics)
}

/// Computes responsive workspace header height, inner padding, and horizontal divider insets aligned 1:1 with `EuvAppShell`.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size in dp.
/// - `SafeAreaInsets` - Hardware safe-area insets reported by the host OS.
/// - `WorkspaceViewportMode` - Active responsive workspace breakpoint tier.
/// - `bool` - Whether scroll-driven chrome auto-hide is currently active.
///
/// # Returns
///
/// - `(f32, Edges, f32, f32)` - Tuple of `(header_height, header_padding, divider_left_inset, divider_right_inset)`.
#[must_use]
pub(crate) fn compute_workspace_header_geometry(
    vp: Size,
    safe: SafeAreaInsets,
    vp_mode: WorkspaceViewportMode,
    chrome_hidden: bool,
) -> (f32, Edges, f32, f32) {
    compute_workspace_header_geometry_for_platform(
        vp,
        safe,
        vp_mode,
        chrome_hidden,
        PlatformKind::Headless,
    )
}

/// Computes responsive workspace header height, inner padding, and horizontal divider insets for a specific host `PlatformKind`.
///
/// Web browsers (`PlatformKind::Web`) render inside a flat rectangular viewport rather than a native curved-glass bezel, so side safe-area insets preserve horizontal cutout clearance without adding synthetic curved-corner top padding when `safe.top == 0`.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size in dp.
/// - `SafeAreaInsets` - Hardware safe-area insets reported by the host OS.
/// - `WorkspaceViewportMode` - Active responsive workspace breakpoint tier.
/// - `bool` - Whether scroll-driven chrome auto-hide is currently active.
/// - `PlatformKind` - Active host platform backend identity.
///
/// # Returns
///
/// - `(f32, Edges, f32, f32)` - Tuple of `(header_height, header_padding, divider_left_inset, divider_right_inset)`.
#[must_use]
pub(crate) fn compute_workspace_header_geometry_for_platform(
    vp: Size,
    safe: SafeAreaInsets,
    vp_mode: WorkspaceViewportMode,
    chrome_hidden: bool,
    platform: PlatformKind,
) -> (f32, Edges, f32, f32) {
    let top_inset: f32 = safe.get_top().max(0.0);
    let left_inset: f32 = safe.get_left().max(0.0);
    let right_inset: f32 = safe.get_right().max(0.0);
    let header_safe: SafeAreaInsets = if top_inset <= 0.5 && left_inset <= 0.5 && right_inset <= 0.5
    {
        SafeAreaInsets::default()
    } else {
        safe
    };
    let vp_w: f32 = vp.get_width().max(240.0);
    let vp_h: f32 = vp.get_height().max(240.0);
    let is_compact: bool = vp_w < VIEWPORT_TABLET_MIN_PX;
    let metrics: ShellViewportMetrics = ShellViewportMetrics::new(
        vp_w,
        vp_h,
        header_safe,
        false,
        false,
        chrome_hidden,
        is_compact,
    );
    let chrome: ResolvedChromeLayout =
        EuvChromeLayoutPolicy::resolve_for_platform(&metrics, platform);
    let mobile_bar_h: f32 = chrome.get_mobile_header_height();
    let mobile_bar_pad: Edges = chrome.get_mobile_header_padding();
    let div_l: f32 = chrome.get_top_divider_left_inset();
    let div_r: f32 = chrome.get_top_divider_right_inset();
    if vp_mode != WorkspaceViewportMode::Desktop || chrome.get_top_bar_in_safe_area() {
        let min_mobile_h: f32 = if vp_mode == WorkspaceViewportMode::Mobile
            && !chrome_hidden
            && !chrome.get_top_bar_in_safe_area()
        {
            mobile_bar_pad.get_top()
                + mobile_bar_pad.get_bottom()
                + SHELL_MOBILE_TOUCH_TARGET_PX
                + 4.0
        } else {
            mobile_bar_h
        };
        return (mobile_bar_h.max(min_mobile_h), mobile_bar_pad, div_l, div_r);
    }
    let desktop_corner_top: f32 =
        if platform != PlatformKind::Web && top_inset <= 0.0 && mobile_bar_pad.get_top() > 0.0 {
            mobile_bar_pad.get_top()
        } else {
            0.0
        };
    let eff_top: f32 = if top_inset > 0.0 {
        top_inset
    } else {
        desktop_corner_top
    };
    let bar_h: f32 = eff_top + SHELL_DESKTOP_HEADER_HEIGHT;
    let bar_pad: Edges = Edges::new(
        eff_top,
        (SPACE_MD + right_inset).max(mobile_bar_pad.get_right()),
        0.0,
        (SPACE_MD + left_inset).max(mobile_bar_pad.get_left()),
    );
    (bar_h, bar_pad, div_l, div_r)
}

/// Computes horizontal and vertical route-stage exclusion insets keeping center workspace views clear of side safe-area rails.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size in dp.
/// - `SafeAreaInsets` - Hardware safe-area insets reported by the host OS.
/// - `bool` - Whether scroll-driven chrome auto-hide is currently active.
///
/// # Returns
///
/// - `Edges` - Stage exclusion insets applied around the center workspace body.
#[must_use]
pub(crate) fn compute_workspace_stage_insets(
    vp: Size,
    safe: SafeAreaInsets,
    chrome_hidden: bool,
) -> Edges {
    let chrome: ResolvedChromeLayout = resolve_workspace_chrome_layout(vp, safe, chrome_hidden);
    let stage: Edges = chrome.get_route_stage_insets();
    Edges::new(
        stage.get_top(),
        stage.get_right().max(safe.get_right().max(0.0)),
        stage.get_bottom(),
        stage.get_left().max(safe.get_left().max(0.0)),
    )
}

/// Attaches a reactive safe-area stage inset scope onto `stage_node` so portrait/landscape rotations keep content clear of side rails.
///
/// # Arguments
///
/// - `NodeId` - Workspace body container node receiving stage insets.
/// - `Signal<Size>` - Reactive viewport size signal.
/// - `Signal<SafeAreaInsets>` - Reactive hardware safe-area insets signal.
fn attach_stage_safe_insets(
    stage_node: NodeId,
    vp_sig: Signal<Size>,
    safe_sig: Signal<SafeAreaInsets>,
) {
    let ctx: Context = Context::current();
    let handle_stage: SceneHandle = ctx.get_scene().clone();
    let (stage_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_pad: Edges =
                compute_workspace_stage_insets(vp_sig.get(), safe_sig.get(), false);
            handle_stage.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(stage_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(stage_node, dirty_sub | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(stage_node, stage_scope);
        },
        (),
    );
}

/// Computes the monotonic non-flashing bottom padding applied to `workspace_shell` above the OS soft keyboard while `composer_dock` keeps its bottom safe-area inset constant.
///
/// # Arguments
///
/// - `bool` - Whether the soft keyboard is currently visible.
/// - `f32` - Reported soft keyboard height in logical pixels.
/// - `f32` - Hardware bottom safe-area inset in logical pixels.
///
/// # Returns
///
/// - `f32` - Excess keyboard clearance `(kb_h - safe_bottom).max(0.0)` guaranteeing monotonic `max(kb_h, safe_bottom)` total bottom clearance with zero upward flash on dismiss.
#[must_use]
pub(crate) fn compute_workspace_keyboard_bottom_padding(
    kb_vis: bool,
    kb_height: f32,
    safe_bottom: f32,
) -> f32 {
    let safe_b: f32 = if safe_bottom.is_finite() {
        safe_bottom.max(0.0)
    } else {
        0.0
    };
    let kb_b: f32 = if kb_vis && kb_height.is_finite() {
        kb_height.max(0.0)
    } else {
        0.0
    };
    (kb_b - safe_b).max(0.0)
}

/// Mounts the canonical `euv-ui` rounded brand logo badge using `EuvBrandLogo::image_for_scale()` with optical inset aligned 1:1 with `EuvAppShell`.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
/// - `f32` - Square badge edge size in logical pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted non-interactive brand logo badge handle.
#[must_use]
pub(crate) fn mount_brand_logo_badge(tokens: ThemeTokens, size_px: f32) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let optical_inset: f32 = (size_px * 0.10).round().max(1.0);
    let inner_px: f32 = (size_px - optical_inset * 2.0).max(8.0);
    let logo_buf: ImageBuffer = EuvBrandLogo::image_for_scale(inner_px, 3.0);
    let badge_radius: f32 = if size_px >= 48.0 {
        (size_px * 0.25).round()
    } else {
        geo.get_radius_md()
    };
    let badge_style: Style = style! {
        Width::Size(Length::Number(size_px))
        Height::Size(Length::Number(size_px))
        Flex::Direction(FlexDirection::Row)
        Flex::Shrink(FlexFactor::None)
        Paint::Radius(Length::Number(badge_radius))
        Paint::Background(pal.get_background())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
    };
    let img_style: Style = style! {
        Width::Size(Length::Number(inner_px))
        Height::Size(Length::Number(inner_px))
        Interact::PointerEvents(PointerEvents::None)
    };
    let badge_node: NodeId = view! {
        row {
            style: badge_style
            image {
                source: logo_buf
                style: img_style
            }
        }
    };
    let ctx: Context = Context::current();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (badge_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(badge_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_background()))
                            .set_border(Border::new(lg.get_border_width(), lp.get_border()));
                        tree.mark_dirty(badge_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[badge_node]);
            tree.attach_scope(badge_node, badge_scope);
        },
        (),
    );
    badge_node
}

/// Resolves `OutlineSurface` icon button paint (`background`, `border`, `radius`) aligned 1-to-1 with `euv-example`'s `resolve_topbar_icon_btn_style`.
///
/// # Arguments
///
/// - `ThemeTokens` - Live theme tokens.
/// - `bool` - Whether the pointer currently hovers over the button.
/// - `bool` - Whether the pointer currently presses the button.
/// - `bool` - Whether pointer hover or press is permitted to shift the button background fill.
///
/// # Returns
///
/// - `(Color, Border, f32)` - Tuple of `(background_color, hover_invariant_border, corner_radius)`.
#[must_use]
fn resolve_icon_action_btn_paint(
    live_tok: ThemeTokens,
    is_hov: bool,
    is_press: bool,
    allow_hover_bg: bool,
) -> (Color, Border, f32) {
    let live_p: ThemePalette = live_tok.get_palette();
    let live_g: ThemeGeometry = live_tok.get_geometry();
    let eff_hov: bool = allow_hover_bg && is_hov;
    let eff_press: bool = allow_hover_bg && is_press;
    let surface: SurfaceColors =
        live_p.interaction_colors(InteractionRole::OutlineSurface, false, eff_hov, eff_press);
    let btn_bg: Color = if eff_hov || eff_press {
        surface.get_bg()
    } else {
        live_p.get_background()
    };
    let border: Border = Border::new(live_g.get_border_width(), surface.get_border());
    (btn_bg, border, live_g.get_radius_md())
}

/// Resolves the square logical button edge size for primary top-bar actions (`>= 44px` on Mobile, `32px` on Desktop/Tablet).
///
/// # Arguments
///
/// - `WorkspaceViewportMode` - Active responsive breakpoint tier.
///
/// # Returns
///
/// - `f32` - Square action button edge size in logical pixels.
#[must_use]
fn shell_action_btn_size_px(vp_mode: WorkspaceViewportMode) -> f32 {
    if vp_mode == WorkspaceViewportMode::Mobile {
        SHELL_MOBILE_TOUCH_TARGET_PX
    } else {
        SHELL_ICON_BTN_SIZE_PX
    }
}

/// Resolves the square logical button edge size for modal and banner close buttons (`>= 44px` on compact `< 640px` viewports, `30px` on wider screens).
///
/// # Arguments
///
/// - `f32` - Active viewport logical width in pixels.
///
/// # Returns
///
/// - `f32` - Square close button edge size in logical pixels.
#[must_use]
fn shell_modal_close_btn_size_px(vp_width: f32) -> f32 {
    if vp_width.is_finite() && vp_width < SHELL_MOBILE_SHEET_BREAKPOINT_PX {
        SHELL_MOBILE_TOUCH_TARGET_PX
    } else {
        SHELL_ICON_BTN_SM_PX
    }
}

/// Draws a crisp three-dot horizontal overflow glyph (`⋯`) centered inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Foreground dot fill color.
fn draw_overflow_dots_glyph(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let min_side: f32 = bounds.get_width().min(bounds.get_height()).max(1.0);
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let radius: f32 = (min_side * 0.11).clamp(1.25, 2.2);
    let step: f32 = (min_side * 0.30).max(radius * 2.4);
    for offset in [-step, 0.0, step].into_iter() {
        dl.push(DrawCommand::Circle {
            center: Point::new(cx + offset, cy),
            radius,
            color,
        });
    }
}

/// Mounts a persistent square vector action button whose painter resolves live theme colors without remounting.
///
/// # Arguments
///
/// - `P` - Custom painter closure receiving `(bounds, display_list, live_tokens)`.
/// - `&str` - Accessible button label for screen readers and UI automation.
/// - `f32` - Square button edge size in logical pixels.
/// - `ThemeTokens` - Initial design tokens.
/// - `bool` - Whether hovering shifts the button background fill (`false` for the desktop topbar).
/// - `F` - Click event handler closure.
///
/// # Returns
///
/// - `NodeId` - Mounted persistent square action button handle.
#[must_use]
fn mount_custom_painted_action_btn<P, F>(
    paint_fn: P,
    a11y_label: &str,
    size_px: f32,
    tokens: ThemeTokens,
    allow_hover_bg: bool,
    on_click: F,
) -> NodeId
where
    P: Fn(Rect, &mut DisplayList, ThemeTokens) + 'static,
    F: Fn(&Event) + 'static,
{
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let (init_bg, init_border, init_radius): (Color, Border, f32) =
        resolve_icon_action_btn_paint(init_tok, false, false, allow_hover_bg);
    let init_hover_paint: Option<PaintStyle> = if allow_hover_bg {
        let (init_hov_bg, _, _): (Color, Border, f32) =
            resolve_icon_action_btn_paint(init_tok, true, false, true);
        Some(
            style! {
                Paint::Radius(Length::Number(init_radius))
                Paint::Background(init_hov_bg)
                Paint::Border(Border::new(init_border.get_width(), init_border.get_color()))
            }
            .get_paint(),
        )
    } else {
        None
    };
    let icon_side: f32 = if size_px >= SHELL_ICON_BTN_SIZE_PX {
        SHELL_TOPBAR_ICON_PX
    } else {
        SHELL_COMPACT_ICON_PX
    };
    let btn_style: Style = style! {
        Width::Size(Length::Number(size_px))
        Height::Size(Length::Number(size_px))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Radius(Length::Number(init_radius))
        Paint::Background(init_bg)
        Paint::Border(Border::new(init_border.get_width(), init_border.get_color()))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    }
    .disable_auto_interactive_tint(!allow_hover_bg);
    let icon_style: Style = style! {
        Width::Size(Length::Number(icon_side))
        Height::Size(Length::Number(icon_side))
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_glyph = move |bounds: Rect, dl: &mut DisplayList| {
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(init_tok);
        paint_fn(bounds, dl, live_tok);
    };
    let label_str: String = a11y_label.to_string();
    let mut ctx: Context = Context::current();
    let micro_scene: SceneHandle = ctx.get_scene().clone();
    let btn_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let btn_slot_click: Rc<Cell<Option<NodeId>>> = Rc::clone(&btn_slot);
    let wrapped_click = move |ev: &Event| {
        if allow_hover_bg && let Some(target_id) = btn_slot_click.get() {
            let reduced: bool = ThemeTokens::is_reduced_motion();
            micro_scene.with_write(
                |tree: &mut SceneTree| {
                    attach_micro_transition(tree, target_id, reduced);
                },
                (),
            );
        }
        on_click(ev);
    };
    let mut icon_node: NodeId = NodeId::default();
    let btn_node: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: label_str
            on_click: wrapped_click
            canvas {
                node_ref: icon_node
                style: icon_style
                painter: paint_glyph
            }
        }
    };
    btn_slot.set(Some(btn_node));
    let hov_sig: Signal<bool> = Signal::new(false);
    let press_sig: Signal<bool> = Signal::new(false);
    ctx.on_pointer_enter(btn_node, move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(true);
    });
    ctx.on_pointer_leave(btn_node, move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(false);
        let _: bool = press_sig.set_if_changed(false);
    });
    ctx.on_pointer_down(btn_node, move |_: &Event| {
        let _: bool = press_sig.set_if_changed(true);
    });
    ctx.on_pointer_up(btn_node, move |_: &Event| {
        let _: bool = press_sig.set_if_changed(false);
    });
    ctx.on_pointer_cancel(btn_node, move |_: &Event| {
        let _: bool = press_sig.set_if_changed(false);
    });
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let (btn_theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            let is_hov: bool = hov_sig.get();
            let is_press: bool = press_sig.get();
            let (bg, border, radius): (Color, Border, f32) =
                resolve_icon_action_btn_paint(live_tok, is_hov, is_press, allow_hover_bg);
            let next_hover: Option<PaintStyle> = if allow_hover_bg {
                let (hov_bg, hov_border, _): (Color, Border, f32) =
                    resolve_icon_action_btn_paint(live_tok, true, false, true);
                Some(
                    style! {
                        Paint::Radius(Length::Number(radius))
                        Paint::Background(hov_bg)
                        Paint::Border(Border::new(hov_border.get_width(), hov_border.get_color()))
                    }
                    .get_paint(),
                )
            } else {
                None
            };
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(bg))
                            .set_border(border)
                            .set_radius(CornerRadius::all(radius))
                            .set_disable_auto_interactive_tint(!allow_hover_bg);
                        let _: &mut SceneNode = node.set_hover_style(next_hover);
                        tree.mark_dirty(btn_node, DIRTY_PAINT);
                    }
                    tree.mark_dirty(icon_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn_node) {
                let _: &mut SceneNode = node.set_hover_style(init_hover_paint);
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            UiThemeState::mark_owned(tree, &[btn_node]);
            tree.attach_scope(btn_node, btn_theme_scope);
        },
        (),
    );
    btn_node
}

/// Mounts a persistent square vector-icon action button whose glyph and `OutlineSurface` paint update cleanly in place on theme switches with zero remounting.
///
/// # Arguments
///
/// - `G` - Closure resolving the active [`AppIconGlyph`] from live [`ThemeTokens`].
/// - `&str` - Accessible button label for screen readers and UI automation.
/// - `f32` - Square button edge size in logical pixels.
/// - `ThemeTokens` - Initial design tokens.
/// - `F` - Click event handler closure.
///
/// # Returns
///
/// - `NodeId` - Mounted persistent square icon button handle.
#[must_use]
fn mount_icon_action_btn_dynamic<G, F>(
    glyph_fn: G,
    a11y_label: &str,
    size_px: f32,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    G: Fn(ThemeTokens) -> AppIconGlyph + 'static,
    F: Fn(&Event) + 'static,
{
    mount_custom_painted_action_btn(
        move |bounds: Rect, dl: &mut DisplayList, live_tok: ThemeTokens| {
            let fg: Color = live_tok.get_palette().get_foreground();
            let glyph: AppIconGlyph = glyph_fn(live_tok);
            draw_app_icon_glyph(glyph, bounds, dl, fg);
        },
        a11y_label,
        size_px,
        tokens,
        true,
        on_click,
    )
}

/// Mounts a top-bar square icon action button whose hover background change is disabled on desktop platforms.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector icon to render inside the button.
/// - `&str` - Accessible button label for screen readers and UI automation.
/// - `f32` - Square button edge size in logical pixels.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - Whether hovering shifts the button background fill.
/// - `F` - Click event handler closure.
///
/// # Returns
///
/// - `NodeId` - Mounted top-bar icon button handle.
#[must_use]
fn mount_topbar_icon_action_btn<F>(
    glyph: AppIconGlyph,
    a11y_label: &str,
    size_px: f32,
    tokens: ThemeTokens,
    allow_hover_bg: bool,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    mount_custom_painted_action_btn(
        move |bounds: Rect, dl: &mut DisplayList, live_tok: ThemeTokens| {
            let fg: Color = live_tok.get_palette().get_foreground();
            draw_app_icon_glyph(glyph, bounds, dl, fg);
        },
        a11y_label,
        size_px,
        tokens,
        allow_hover_bg,
        on_click,
    )
}

/// Draws a crisp left-pointing chevron vector glyph inside `bounds` for header back navigation.
///
/// # Arguments
///
/// - `Rect` - Target icon canvas bounds.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Stroke ink color.
fn draw_back_chevron_glyph(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let w: f32 = bounds.get_width();
    let h: f32 = bounds.get_height();
    let cx: f32 = bounds.get_x() + w * 0.5;
    let cy: f32 = bounds.get_y() + h * 0.5;
    let dx: f32 = (w * 0.16).clamp(2.5, 4.5);
    let dy: f32 = (h * 0.28).clamp(4.0, 7.0);
    let sw: f32 = 1.75;
    let tip: Point = Point::new(cx - dx, cy);
    dl.push(DrawCommand::Line {
        from: Point::new(cx + dx, cy - dy),
        to: tip,
        color,
        width: sw,
    });
    dl.push(DrawCommand::Line {
        from: tip,
        to: Point::new(cx + dx, cy + dy),
        color,
        width: sw,
    });
}

/// Mounts the topbar route-history back chevron button honoring desktop top-bar hover invariance.
///
/// # Arguments
///
/// - `&str` - Accessible button label.
/// - `f32` - Square button edge size in logical pixels.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - Whether hover background tint is permitted (`false` on Desktop PC top-bar).
/// - `F` - Click callback invoked to pop the route history stack.
///
/// # Returns
///
/// - `NodeId` - Mounted back chevron button handle.
#[must_use]
fn mount_back_chevron_action_btn<F>(
    a11y_label: &str,
    size_px: f32,
    tokens: ThemeTokens,
    allow_hover_bg: bool,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    mount_custom_painted_action_btn(
        |bounds: Rect, dl: &mut DisplayList, live_tok: ThemeTokens| {
            let fg: Color = live_tok.get_palette().get_foreground();
            draw_back_chevron_glyph(bounds, dl, fg);
        },
        a11y_label,
        size_px,
        tokens,
        allow_hover_bg,
        on_click,
    )
}

/// Animates the top-right overflow popover card symmetrically using unified `MOTION_POPOVER_SECS` (`300ms`) enter/exit curves without double-fading its parent backdrop portal.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Full-screen dismissal backdrop portal node.
/// - `NodeId` - Floating overflow popover card node.
/// - `bool` - `true` to open, `false` to dismiss.
/// - `bool` - When `true`, settles instantaneously (`0ms`) without scheduling transition frames.
fn animate_overflow_popover_visibility(
    tree: &mut SceneTree,
    backdrop: NodeId,
    card: NodeId,
    open: bool,
    reduced_motion: bool,
) {
    if open {
        animate_popover_enter(tree, backdrop, card, reduced_motion);
    } else {
        animate_popover_exit(tree, backdrop, card, reduced_motion);
    }
}

/// Mounts the topbar `...` overflow action button using vector-painted dots with desktop hover invariance.
///
/// # Arguments
///
/// - `&str` - Accessible button label.
/// - `f32` - Square button edge size in logical pixels.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - Whether hover/press background fills are enabled.
/// - `F` - Click callback invoked when activated.
///
/// # Returns
///
/// - `NodeId` - Mounted overflow action button handle.
fn mount_overflow_action_btn<F>(
    a11y_label: &str,
    size_px: f32,
    tokens: ThemeTokens,
    allow_hover_bg: bool,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    mount_custom_painted_action_btn(
        |bounds: Rect, dl: &mut DisplayList, live_tok: ThemeTokens| {
            let fg: Color = live_tok.get_palette().get_foreground();
            draw_overflow_dots_glyph(bounds, dl, fg);
        },
        a11y_label,
        size_px,
        tokens,
        allow_hover_bg,
        on_click,
    )
}

/// Mounts a compact square vector-icon action button with `OutlineSurface` hover/press feedback and accessible label.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector icon to render inside the button.
/// - `&str` - Accessible button label for screen readers and UI automation.
/// - `f32` - Square button edge size in logical pixels.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click event handler closure.
///
/// # Returns
///
/// - `NodeId` - Mounted square icon button handle.
#[must_use]
pub(crate) fn mount_icon_action_btn<F>(
    glyph: AppIconGlyph,
    a11y_label: &str,
    size_px: f32,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    mount_icon_action_btn_dynamic(
        move |_: ThemeTokens| glyph,
        a11y_label,
        size_px,
        tokens,
        on_click,
    )
}

/// Attaches shared `Escape` / `Back` dismissal handlers onto every node in `targets` for `layer`.
///
/// # Arguments
///
/// - `&mut Context` - Active reactive UI context.
/// - `&[NodeId]` - Overlay nodes listening for Escape or system Back key presses.
/// - `&AgentClientState` - Shared reactive client state.
/// - `OverlayLayer` - Target overlay layer dismissed when active.
pub(crate) fn attach_overlay_escape_handlers(
    ctx: &mut Context,
    targets: &[NodeId],
    state: &AgentClientState,
    layer: OverlayLayer,
) {
    for target in targets.iter().copied() {
        let st_key: AgentClientState = state.clone();
        ctx.on_key(target, move |ev: &Event| {
            if matches!(
                ev.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && !EuvOverlayStack::has_fullscreen()
                && st_key.overlay_signal(layer).get_untracked()
                && st_key.is_top_overlay(layer)
            {
                if layer == OverlayLayer::TabletHistoryDrawer
                    && st_key.get_history_multi_select().get_untracked()
                {
                    st_key.exit_history_multi_select();
                } else {
                    st_key.close_overlay(layer);
                }
            }
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(target) {
                    let is_dialog: bool = node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Dialog);
                    let is_barrier_container: bool =
                        matches!(node.get_kind(), NodeKind::Portal) || is_dialog;
                    if is_barrier_container {
                        let _: &mut InteractionState =
                            node.get_mut_interaction().set_focusable(false);
                    }
                }
            },
            (),
        );
    }
}

/// Computes the effective bottom clearance in logical pixels combining OS safe area and any active soft keyboard height.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Active OS safe-area insets.
/// - `bool` - Whether the soft keyboard is currently visible.
/// - `f32` - Active soft keyboard height in logical pixels.
///
/// # Returns
///
/// - `f32` - Non-negative bottom inset clearance in logical pixels.
#[must_use]
pub(crate) fn effective_bottom_clearance(
    safe: SafeAreaInsets,
    keyboard_visible: bool,
    keyboard_height: f32,
) -> f32 {
    let safe_b: f32 = safe.get_bottom().max(0.0);
    let kb_b: f32 = if keyboard_visible && keyboard_height.is_finite() {
        keyboard_height.max(0.0)
    } else {
        0.0
    };
    safe_b.max(kb_b)
}

/// Mounts an auto-fit compact configuration modal with safe-area + IME keyboard backdrop padding, LIFO overlay stack support, and smooth `180ms` enter / `140ms` exit animations.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `OverlayLayer` - Stack layer identifier owning visibility and dismissal order.
/// - `&str` - Modal title displayed in the compact header bar.
/// - `&str` - Overlay stack registration identifier.
/// - `NodeId` - Mounted scrollable content body node.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted modal portal handle.
#[must_use]
pub(crate) fn mount_compact_config_modal(
    state: &AgentClientState,
    layer: OverlayLayer,
    title: &str,
    overlay_name: &str,
    body: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let open: Signal<bool> = state.overlay_signal(layer);
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let kb_vis_sig: Signal<bool> = ctx.get_keyboard_visible();
    let kb_h_sig: Signal<f32> = ctx.get_keyboard_height();
    let init_vp_w: f32 = vp_sig.get_untracked().get_width();
    let init_mobile_sheet: bool = init_vp_w < SHELL_MOBILE_SHEET_BREAKPOINT_PX;
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_bottom: f32 = effective_bottom_clearance(
        init_safe,
        kb_vis_sig.get_untracked(),
        kb_h_sig.get_untracked(),
    );
    let init_pad_edge: f32 = if init_mobile_sheet {
        SPACE_XS
    } else {
        SPACE_MD
    };
    let init_safe_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0) + init_pad_edge,
        init_safe.get_right().max(0.0) + init_pad_edge,
        init_bottom + init_pad_edge,
        init_safe.get_left().max(0.0) + init_pad_edge,
    );
    let st_close: AgentClientState = state.clone();
    let on_close = move |_: &Event| {
        st_close.close_overlay(layer);
    };
    let loc: AppLocale = state.active_locale_untracked();
    let close_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        t(loc, I18N_KEY_EXPLORER_CLOSE),
        shell_modal_close_btn_size_px(init_vp_w),
        init_tok,
        on_close,
    );
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_heading()))
        Text::Weight(FontWeight::Bold)
        Text::Color(pal.get_foreground())
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let visible_title: String = match layer {
        OverlayLayer::SettingsModal => t(loc, I18N_KEY_SHELL_MODAL_SETTINGS).to_string(),
        OverlayLayer::CommandPalette => t(loc, I18N_KEY_PALETTE_TITLE).to_string(),
        OverlayLayer::ExportModal => t(loc, I18N_KEY_EXPORT_MODAL_TITLE).to_string(),
        OverlayLayer::AttachModal => t(loc, I18N_KEY_ATTACH_MODAL_TITLE).to_string(),
        _ => title.to_string(),
    };
    let title_text: String = title.to_string();
    let init_hdr_h_pad: f32 = if init_mobile_sheet {
        SPACE_MD
    } else {
        SPACE_LG
    };
    let header_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(SPACE_SM, init_hdr_h_pad, SPACE_SM, init_hdr_h_pad))
        Paint::Background(pal.get_card())
        Flex::Shrink(FlexFactor::None)
    };
    let mut title_node: NodeId = NodeId::default();
    let header_row: NodeId = view! {
        row {
            style: header_style
            text {
                node_ref: title_node
                style: title_style
                { visible_title }
            }
            { close_btn }
        }
    };
    let divider: NodeId = view! {
        EuvDivider {
            tokens: init_tok
        }
    };
    let init_body_pad: f32 = if init_mobile_sheet {
        SPACE_MD
    } else {
        SPACE_LG
    };
    let is_split_scroll_modal: bool = layer == OverlayLayer::SettingsModal;
    let body_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(init_body_pad))
        Paint::Background(pal.get_card())
        Layout::Overflow(if is_split_scroll_modal {
            Overflow::Hidden
            } else {
                Overflow::Scroll
        })
    };
    let body_wrap: NodeId = if is_split_scroll_modal {
        view! {
            column {
                style: body_wrap_style
                { body }
            }
        }
    } else {
        view! {
            scroll {
                style: body_wrap_style
                { body }
            }
        }
    };
    let portal_style: Style = style! {
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(init_safe_pad)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(pal.get_overlay())
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL + 10))
        Layout::Display(Display::None)
    };
    let dismiss_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
    };
    let init_dialog_w: Length = if init_mobile_sheet {
        Length::Percent(SHELL_MOBILE_SHEET_WIDTH_PERCENT)
    } else {
        Length::Percent(92.0)
    };
    let init_dialog_max_w: Length = if init_mobile_sheet {
        Length::Percent(100.0)
    } else {
        Length::Number(SHELL_CONFIG_MODAL_MAX_WIDTH_PX)
    };
    let init_dialog_max_h: Length = if init_mobile_sheet {
        Length::Percent(SHELL_MOBILE_SHEET_MAX_H_PERCENT)
    } else {
        Length::Percent(84.0)
    };
    let init_dialog_radius: f32 = if init_mobile_sheet {
        geo.get_radius_lg()
    } else {
        geo.get_radius_xl()
    };
    let dialog_style: Style = style! {
        Width::Size(init_dialog_w)
        Width::Max(init_dialog_max_w)
        Height::Max(init_dialog_max_h)
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(init_dialog_radius))
        Layout::Overflow(Overflow::Hidden)
    };
    let mut dismiss_wrap: NodeId = NodeId::default();
    let mut dialog: NodeId = NodeId::default();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            column {
                node_ref: dismiss_wrap
                style: dismiss_wrap_style
                column {
                    node_ref: dialog
                    style: dialog_style
                    role: A11yRole::Dialog
                    a11y_label: title_text
                    { header_row }
                    { divider }
                    { body_wrap }
                }
            }
        }
    };
    let st_dismiss: AgentClientState = state.clone();
    ctx.on_click(dismiss_wrap, move |ui_event: &Event| {
        if ui_event.get_target() == dismiss_wrap && !EuvOverlayStack::has_fullscreen() {
            st_dismiss.close_overlay(layer);
        }
    });
    let st_backdrop_dismiss: AgentClientState = state.clone();
    ctx.on_pointer_down(backdrop, move |ui_event: &Event| {
        if ui_event.get_target() == backdrop && !EuvOverlayStack::has_fullscreen() {
            st_backdrop_dismiss.close_overlay(layer);
        }
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(backdrop) {
                let _: &mut PaintStyle = node
                    .get_mut_style()
                    .get_mut_paint()
                    .set_cursor(CursorIcon::Default);
                tree.mark_dirty(backdrop, DIRTY_PAINT);
            }
        },
        (),
    );
    attach_overlay_escape_handlers(&mut ctx, &[dialog], state, layer);
    let prev_modal_open: Cell<bool> = Cell::new(false);
    let prev_modal_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let overlay_label: String = overlay_name.to_string();
    let (modal_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = EuvOverlayStack::bind_signal(open, &overlay_label, Z_INDEX_MODAL);
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_modal_theme.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_overlay()));
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(dialog) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_card()))
                            .set_border(Border::new(lg.get_border_width(), lp.get_border()));
                        tree.mark_dirty(dialog, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(header_row) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_card()));
                        tree.mark_dirty(header_row, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(title_node) {
                        let _: &mut TextStyle = node
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(lp.get_foreground());
                        tree.mark_dirty(title_node, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(body_wrap) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_card()));
                        tree.mark_dirty(body_wrap, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let next_z: i32 = st_z.overlay_z_index(layer);
            handle_z.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_z_index() != next_z {
                            let _: &mut LayoutStyle = layout.set_z_index(next_z);
                            tree.mark_dirty(backdrop, DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let live_vp_w: f32 = vp_sig.get().get_width();
            let is_mobile_sheet: bool = live_vp_w < SHELL_MOBILE_SHEET_BREAKPOINT_PX;
            let bottom: f32 = effective_bottom_clearance(safe, kb_vis_sig.get(), kb_h_sig.get());
            let pad_edge: f32 = if is_mobile_sheet { SPACE_XS } else { SPACE_MD };
            let next_pad: Edges = Edges::new(
                safe.get_top().max(0.0) + pad_edge,
                safe.get_right().max(0.0) + pad_edge,
                bottom + pad_edge,
                safe.get_left().max(0.0) + pad_edge,
            );
            let next_dialog_w: Length = if is_mobile_sheet {
                Length::Percent(SHELL_MOBILE_SHEET_WIDTH_PERCENT)
            } else {
                Length::Percent(92.0)
            };
            let next_dialog_max_w: Length = if is_mobile_sheet {
                Length::Percent(100.0)
            } else {
                Length::Number(SHELL_CONFIG_MODAL_MAX_WIDTH_PX)
            };
            let next_dialog_max_h: Length = if is_mobile_sheet {
                Length::Percent(SHELL_MOBILE_SHEET_MAX_H_PERCENT)
            } else {
                Length::Percent(84.0)
            };
            let next_hdr_h_pad: f32 = if is_mobile_sheet { SPACE_MD } else { SPACE_LG };
            let next_hdr_pad: Edges =
                Edges::new(SPACE_SM, next_hdr_h_pad, SPACE_SM, next_hdr_h_pad);
            let next_body_pad: Edges = Edges::all(next_hdr_h_pad);
            let next_close_sz: Length = Length::Number(shell_modal_close_btn_size_px(live_vp_w));
            let live_geo: ThemeGeometry =
                UiThemeState::live_tokens_untracked(init_tok).get_geometry();
            let next_radius: f32 = if is_mobile_sheet {
                live_geo.get_radius_lg()
            } else {
                live_geo.get_radius_xl()
            };
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            tree.mark_dirty(backdrop, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(dialog) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_width() != next_dialog_w
                            || layout.get_max_width() != next_dialog_max_w
                            || layout.get_max_height() != next_dialog_max_h
                        {
                            let _: &mut LayoutStyle = layout
                                .set_width(next_dialog_w)
                                .set_max_width(next_dialog_max_w)
                                .set_max_height(next_dialog_max_h);
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_radius(CornerRadius::all(next_radius));
                            tree.mark_dirty(dialog, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(header_row) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_hdr_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_hdr_pad);
                            tree.mark_dirty(header_row, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(body_wrap) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_body_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_body_pad);
                            tree.mark_dirty(body_wrap, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(close_btn) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_width() != next_close_sz
                            || layout.get_height() != next_close_sz
                        {
                            let _: &mut LayoutStyle =
                                layout.set_width(next_close_sz).set_height(next_close_sz);
                            tree.mark_dirty(close_btn, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_open: bool = st_vis.is_layer_visible(layer);
            let stack: Vec<OverlayLayer> = st_vis.get_overlay_stack().get();
            let is_buried: bool = !is_open && stack.contains(&layer);
            let was_open: bool = prev_modal_open.replace(is_open);
            let reduced: bool = is_app_reduced_motion(&st_vis);
            if is_buried {
                handle_open.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(body_wrap, Point::default());
                        animate_modal_exit(tree, backdrop, dialog, true);
                    },
                    (),
                );
                return;
            }
            if is_open == was_open {
                return;
            }
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if is_open {
                        animate_modal_enter(tree, backdrop, dialog, reduced);
                    } else {
                        tree.set_scroll_offset(body_wrap, Point::default());
                        animate_modal_exit(tree, backdrop, dialog, reduced);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[backdrop, dialog, header_row, title_node, body_wrap]);
            tree.attach_scope(backdrop, modal_scope);
        },
        (),
    );
    backdrop
}

/// Mounts a 100% full-viewport edge-to-edge overlay portal (used for native phone-call Voice Call UI and Mobile Code Viewer) with smooth vertical slide-up enter/exit transitions.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `OverlayLayer` - Stack layer identifier owning visibility and dismissal order.
/// - `&str` - Accessible dialog label for screen readers.
/// - `&str` - Overlay stack registration identifier.
/// - `NodeId` - Mounted full-screen surface body node.
/// - `bool` - When `true`, applies reactive OS safe-area and keyboard insets on the inner surface; set `false` when `body` handles its own internal safe-area padding edge-to-edge.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted full-screen overlay portal handle.
#[must_use]
pub(crate) fn mount_fullscreen_overlay(
    state: &AgentClientState,
    layer: OverlayLayer,
    a11y_label: &str,
    overlay_name: &str,
    body: NodeId,
    apply_safe_padding: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let open: Signal<bool> = state.overlay_signal(layer);
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let kb_vis_sig: Signal<bool> = ctx.get_keyboard_visible();
    let kb_h_sig: Signal<f32> = ctx.get_keyboard_height();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_bottom: f32 = effective_bottom_clearance(
        init_safe,
        kb_vis_sig.get_untracked(),
        kb_h_sig.get_untracked(),
    );
    let init_pad: Edges = if apply_safe_padding {
        Edges::new(
            init_safe.get_top().max(0.0),
            init_safe.get_right().max(0.0),
            init_bottom,
            init_safe.get_left().max(0.0),
        )
    } else {
        Edges::all(0.0)
    };
    let portal_style: Style = style! {
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_overlay())
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL + 10))
        Layout::Display(Display::None)
    };
    let surface_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(init_pad)
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
        Layout::Overflow(Overflow::Hidden)
    };
    let mut surface_node: NodeId = NodeId::default();
    let label_owned: String = a11y_label.to_string();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            column {
                node_ref: surface_node
                style: surface_style
                role: A11yRole::Dialog
                a11y_label: label_owned
                { body }
            }
        }
    };
    attach_overlay_escape_handlers(&mut ctx, &[backdrop, surface_node, body], state, layer);
    if !apply_safe_padding {
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(body) {
                    let _: &mut InteractionState = node.get_mut_interaction().set_focusable(false);
                }
            },
            (),
        );
    }
    let prev_open: Cell<bool> = Cell::new(false);
    let prev_fs_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let overlay_label: String = overlay_name.to_string();
    let (fs_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = EuvOverlayStack::bind_signal(open, &overlay_label, Z_INDEX_MODAL);
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_fs_theme.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_overlay()));
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(surface_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_background()));
                        tree.mark_dirty(surface_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let next_z: i32 = st_z.overlay_z_index(layer);
            handle_z.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_z_index() != next_z {
                            let _: &mut LayoutStyle = layout.set_z_index(next_z);
                            tree.mark_dirty(backdrop, DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            if !apply_safe_padding {
                return;
            }
            let safe: SafeAreaInsets = safe_sig.get();
            let bottom: f32 = effective_bottom_clearance(safe, kb_vis_sig.get(), kb_h_sig.get());
            let next_pad: Edges = Edges::new(
                safe.get_top().max(0.0),
                safe.get_right().max(0.0),
                bottom,
                safe.get_left().max(0.0),
            );
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(surface_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            tree.mark_dirty(surface_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_open: bool = st_vis.is_layer_visible(layer);
            let stack: Vec<OverlayLayer> = st_vis.get_overlay_stack().get();
            let is_buried: bool = !is_open && stack.contains(&layer);
            let was_open: bool = prev_open.replace(is_open);
            let reduced: bool = is_app_reduced_motion(&st_vis);
            if is_buried {
                handle_open.with_write(
                    |tree: &mut SceneTree| {
                        animate_fullscreen_sheet_exit(tree, backdrop, surface_node, true);
                    },
                    (),
                );
                return;
            }
            if is_open == was_open {
                return;
            }
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if is_open {
                        animate_fullscreen_sheet_enter(tree, backdrop, surface_node, reduced);
                    } else {
                        animate_fullscreen_sheet_exit(tree, backdrop, surface_node, reduced);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[backdrop, surface_node]);
            tree.attach_scope(backdrop, fs_scope);
        },
        (),
    );
    backdrop
}

/// Computes the internal safe-area + keyboard padding applied inside a full-height flush-edge slide-over drawer surface.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Active OS safe-area insets.
/// - `DrawerSide` - Edge anchoring the drawer (`Left` applies left safe inset; `Right` applies right safe inset).
/// - `bool` - Whether the soft keyboard is currently visible.
/// - `f32` - Active soft keyboard height in logical pixels.
///
/// # Returns
///
/// - `Edges` - Internal surface padding keeping drawer content clear of notch, home indicator, and soft keyboard while the drawer background stays flush edge-to-edge.
#[must_use]
fn drawer_internal_safe_padding(
    safe: SafeAreaInsets,
    side: DrawerSide,
    kb_visible: bool,
    kb_height: f32,
) -> Edges {
    let bottom: f32 = effective_bottom_clearance(safe, kb_visible, kb_height);
    let left: f32 = if side == DrawerSide::Left {
        safe.get_left().max(0.0)
    } else {
        0.0
    };
    let right: f32 = if side == DrawerSide::Right {
        safe.get_right().max(0.0)
    } else {
        0.0
    };
    let top_raw: f32 = safe.get_top().max(0.0);
    let has_side_safe: bool = safe.get_left().max(safe.get_right()) > 0.5;
    let eff_top: f32 = if top_raw <= 0.5 && has_side_safe {
        SPACE_SM
    } else {
        top_raw
    };
    Edges::new(eff_top, right, bottom, left)
}

/// Mounts a canonical `euv-ui` full-height flush-edge slide-over drawer aligned 1:1 with `EuvAppShell` & `EuvDrawer`, complete with smooth directional slide animations, internal safe-area padding, backdrop tint invariance, and interactive drag/swipe-to-close gestures.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `OverlayLayer` - LIFO overlay stack layer owned by this drawer.
/// - `DrawerSide` - Viewport edge anchoring the drawer (`Left` sidebar or `Right` code/files explorer).
/// - `(&str, &str, &str)` - Tuple of `(title, a11y_label, overlay_name)` identifiers for the drawer.
/// - `NodeId` - Mounted drawer content body node.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted canonical slide-over drawer portal handle.
#[must_use]
pub(crate) fn mount_slide_over_drawer(
    state: &AgentClientState,
    layer: OverlayLayer,
    side: DrawerSide,
    labels: (&str, &str, &str),
    body: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let (title, a11y_label, overlay_name): (&str, &str, &str) = labels;
    let mut ctx: Context = Context::current();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let open: Signal<bool> = state.overlay_signal(layer);
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let kb_vis_sig: Signal<bool> = ctx.get_keyboard_visible();
    let kb_h_sig: Signal<f32> = ctx.get_keyboard_height();
    let init_vp_w: f32 = vp_sig.get_untracked().get_width();
    let init_panel_w: f32 = compute_drawer_width(init_vp_w, side);
    let init_inner_pad: Edges = drawer_internal_safe_padding(
        safe_sig.get_untracked(),
        side,
        kb_vis_sig.get_untracked(),
        kb_h_sig.get_untracked(),
    );
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_body()))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let title_group_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(pal.get_card())
        Flex::Shrink(FlexFactor::None)
    };
    let title_owned: String = title.to_string();
    let brand_badge: Option<NodeId> = if side == DrawerSide::Left {
        Some(mount_brand_logo_badge(init_tok, SHELL_BRAND_BADGE_SIZE_PX))
    } else {
        None
    };
    let mut title_node: NodeId = NodeId::default();
    let hdr_row: NodeId = view! {
        row {
            style: hdr_style
            row {
                style: title_group_style
                if let Some(badge) = brand_badge {
                    { badge }
                }
                text {
                    node_ref: title_node
                    style: title_style
                    { title_owned }
                }
            }
        }
    };
    let hdr_div: NodeId = view! {
        EuvDivider {
            tokens: init_tok
        }
    };
    let body_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    let inner_col_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(init_inner_pad)
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_card())
        Layout::Overflow(Overflow::Hidden)
    };
    let grabber_style: Style = style! {
        Width::Size(Length::Number(SHELL_DRAWER_GRABBER_WIDTH_PX))
        Height::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Row)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(pal.get_card())
        Interact::Cursor(CursorIcon::ColResize)
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
    };
    let grabber_pill_style: Style = style! {
        Width::Size(Length::Number(SHELL_DRAWER_GRABBER_PILL_W_PX))
        Height::Size(Length::Number(SHELL_DRAWER_GRABBER_PILL_H_PX))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Paint::Background(pal.get_muted_foreground().with_alpha(128))
        Interact::PointerEvents(PointerEvents::None)
    };
    let panel_style: Style = style! {
        Width::Size(Length::Number(init_panel_w))
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Stretch)
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Layout::Overflow(Overflow::Hidden)
    };
    let portal_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        if side == DrawerSide::Left { Flex::JustifyContent(JustifyContent::Start) } else { Flex::JustifyContent(JustifyContent::End) }
        Flex::AlignItems(AlignItems::Stretch)
        Paint::Background(pal.get_overlay())
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_DRAWER))
        Layout::Display(Display::None)
    };
    let mut grabber_pill: NodeId = NodeId::default();
    let grabber: NodeId = view! {
        row {
            style: grabber_style
            view {
                node_ref: grabber_pill
                style: grabber_pill_style
            }
        }
    };
    let mut inner_col: NodeId = NodeId::default();
    let mut panel: NodeId = NodeId::default();
    let a11y_owned: String = a11y_label.to_string();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            row {
                node_ref: panel
                style: panel_style
                role: A11yRole::Dialog
                a11y_label: a11y_owned
                if side == DrawerSide::Right {
                    { grabber }
                }
                column {
                    node_ref: inner_col
                    style: inner_col_style
                    { hdr_row }
                    { hdr_div }
                    column {
                        style: body_wrap_style
                        { body }
                    }
                }
                if side == DrawerSide::Left {
                    { grabber }
                }
            }
        }
    };
    let swipe_armed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let swipe_dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let swipe_moved: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let swipe_expanded: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let swipe_start_x: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let swipe_start_y: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let close_dir_sign: f32 = match side {
        DrawerSide::Left => -1.0,
        DrawerSide::Right => 1.0,
    };
    for target_node in [grabber, panel, backdrop].into_iter() {
        let armed_down: Rc<Cell<bool>> = Rc::clone(&swipe_armed);
        let drag_down: Rc<Cell<bool>> = Rc::clone(&swipe_dragging);
        let moved_down: Rc<Cell<bool>> = Rc::clone(&swipe_moved);
        let sx_down: Rc<Cell<f32>> = Rc::clone(&swipe_start_x);
        let sy_down: Rc<Cell<f32>> = Rc::clone(&swipe_start_y);
        let h_down: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_down(target_node, move |ev: &Event| {
            if let EventKind::PointerDown(pt) = ev.get_kind() {
                armed_down.set(true);
                drag_down.set(false);
                moved_down.set(false);
                sx_down.set(pt.get_x());
                sy_down.set(pt.get_y());
                if target_node == grabber {
                    h_down.with_write(
                        |tree: &mut SceneTree| {
                            tree.cancel_subtree_transitions(backdrop);
                        },
                        (),
                    );
                }
            }
        });
        let armed_move: Rc<Cell<bool>> = Rc::clone(&swipe_armed);
        let drag_move: Rc<Cell<bool>> = Rc::clone(&swipe_dragging);
        let moved_move: Rc<Cell<bool>> = Rc::clone(&swipe_moved);
        let exp_move: Rc<Cell<bool>> = Rc::clone(&swipe_expanded);
        let sx_move: Rc<Cell<f32>> = Rc::clone(&swipe_start_x);
        let sy_move: Rc<Cell<f32>> = Rc::clone(&swipe_start_y);
        let h_move: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_move(target_node, move |ev: &Event| {
            if !armed_move.get() {
                return;
            }
            if let EventKind::PointerMove(pt) = ev.get_kind() {
                let dx: f32 = pt.get_x() - sx_move.get();
                let dy: f32 = pt.get_y() - sy_move.get();
                if !drag_move.get() {
                    if dy.abs() >= SHELL_SWIPE_VERTICAL_LOCK_PX && dy.abs() > dx.abs() {
                        armed_move.set(false);
                        return;
                    }
                    if dx.abs() >= SHELL_SWIPE_DRAG_START_PX
                        && dx.abs() > dy.abs() * SHELL_SWIPE_DIR_RATIO
                    {
                        drag_move.set(true);
                        moved_move.set(true);
                    } else {
                        return;
                    }
                }
                let vp_w: f32 = vp_sig.get_untracked().get_width();
                let def_w: f32 = compute_drawer_width(vp_w, side);
                let max_w: f32 = AgentSafeSync::clamp_f32(
                    vp_w * SHELL_DRAWER_MAX_EXPAND_RATIO,
                    def_w,
                    (vp_w - 24.0).max(def_w),
                );
                let outward_dx: f32 = -dx * close_dir_sign;
                let base_w: f32 = if exp_move.get() { max_w } else { def_w };
                let (next_w, tx): (f32, f32) = if outward_dx > 0.0 {
                    (
                        AgentSafeSync::clamp_f32(base_w + outward_dx, def_w, max_w),
                        0.0,
                    )
                } else if exp_move.get() {
                    let shrunk: f32 = AgentSafeSync::clamp_f32(max_w + outward_dx, def_w, max_w);
                    (shrunk, 0.0)
                } else {
                    let slide_tx: f32 = match side {
                        DrawerSide::Left => AgentSafeSync::clamp_f32(dx, -def_w, 0.0),
                        DrawerSide::Right => AgentSafeSync::clamp_f32(dx, 0.0, def_w),
                    };
                    (def_w, slide_tx)
                };
                h_move.with_write(
                    |tree: &mut SceneTree| {
                        tree.cancel_subtree_transitions(backdrop);
                        if let Some(node) = tree.get_node_mut(panel) {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(next_w));
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::new(tx, 0.0, 1.0, 1.0, 0.0));
                            tree.mark_dirty(panel, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            }
        });
        let armed_up: Rc<Cell<bool>> = Rc::clone(&swipe_armed);
        let drag_up: Rc<Cell<bool>> = Rc::clone(&swipe_dragging);
        let moved_up: Rc<Cell<bool>> = Rc::clone(&swipe_moved);
        let exp_up: Rc<Cell<bool>> = Rc::clone(&swipe_expanded);
        let sx_up: Rc<Cell<f32>> = Rc::clone(&swipe_start_x);
        let sy_up: Rc<Cell<f32>> = Rc::clone(&swipe_start_y);
        let h_up: SceneHandle = ctx.get_scene().clone();
        let st_up: AgentClientState = state.clone();
        ctx.on_pointer_up(target_node, move |ev: &Event| {
            let was_armed: bool = armed_up.replace(false);
            let was_dragging: bool = drag_up.replace(false);
            let was_moved: bool = moved_up.replace(false);
            if !was_armed {
                return;
            }
            let (dx, dy): (f32, f32) = match ev.get_kind() {
                EventKind::PointerUp(pt) => (pt.get_x() - sx_up.get(), pt.get_y() - sy_up.get()),
                _ => (0.0, 0.0),
            };
            let outward_dx: f32 = -dx * close_dir_sign;
            let inward_dx: f32 = dx * close_dir_sign;
            let vp_w: f32 = vp_sig.get_untracked().get_width();
            let def_w: f32 = compute_drawer_width(vp_w, side);
            let max_w: f32 = AgentSafeSync::clamp_f32(
                vp_w * SHELL_DRAWER_MAX_EXPAND_RATIO,
                def_w,
                (vp_w - 24.0).max(def_w),
            );
            if target_node == backdrop && !was_dragging && !was_moved && ev.get_target() == backdrop
            {
                exp_up.set(false);
                st_up.close_overlay(layer);
            } else if was_dragging && outward_dx >= SHELL_DRAWER_EXPAND_THRESHOLD_PX {
                exp_up.set(true);
                h_up.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(panel) {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(max_w));
                            tree.mark_dirty(panel, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        animate_drawer_snap_back(
                            tree,
                            backdrop,
                            panel,
                            is_app_reduced_motion(&st_up),
                        );
                    },
                    (),
                );
            } else if exp_up.get() && inward_dx >= SHELL_DRAWER_COLLAPSE_THRESHOLD_PX {
                exp_up.set(false);
                h_up.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(panel) {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(def_w));
                            tree.mark_dirty(panel, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        animate_drawer_snap_back(
                            tree,
                            backdrop,
                            panel,
                            is_app_reduced_motion(&st_up),
                        );
                    },
                    (),
                );
            } else if !exp_up.get()
                && (inward_dx >= SHELL_DRAWER_COLLAPSE_THRESHOLD_PX
                    || is_horizontal_swipe_trigger(dx, dy, close_dir_sign))
            {
                exp_up.set(false);
                st_up.close_overlay(layer);
            } else if was_dragging {
                let target_w: f32 = if exp_up.get() { max_w } else { def_w };
                let reduced: bool = is_app_reduced_motion(&st_up);
                h_up.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(panel) {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(target_w));
                            tree.mark_dirty(panel, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        animate_drawer_snap_back(tree, backdrop, panel, reduced);
                    },
                    (),
                );
            }
        });
        let armed_cancel: Rc<Cell<bool>> = Rc::clone(&swipe_armed);
        let drag_cancel: Rc<Cell<bool>> = Rc::clone(&swipe_dragging);
        let moved_cancel: Rc<Cell<bool>> = Rc::clone(&swipe_moved);
        let exp_cancel: Rc<Cell<bool>> = Rc::clone(&swipe_expanded);
        let h_cancel: SceneHandle = ctx.get_scene().clone();
        let st_cancel: AgentClientState = state.clone();
        ctx.on_pointer_cancel(target_node, move |_: &Event| {
            armed_cancel.set(false);
            moved_cancel.set(false);
            if drag_cancel.replace(false) {
                let vp_w: f32 = vp_sig.get_untracked().get_width();
                let def_w: f32 = compute_drawer_width(vp_w, side);
                let max_w: f32 = AgentSafeSync::clamp_f32(
                    vp_w * SHELL_DRAWER_MAX_EXPAND_RATIO,
                    def_w,
                    (vp_w - 24.0).max(def_w),
                );
                let target_w: f32 = if exp_cancel.get() { max_w } else { def_w };
                let reduced: bool = is_app_reduced_motion(&st_cancel);
                h_cancel.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(panel) {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(target_w));
                            tree.mark_dirty(panel, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        animate_drawer_snap_back(tree, backdrop, panel, reduced);
                    },
                    (),
                );
            }
        });
    }
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for bg_node in [panel, backdrop].into_iter() {
                if let Some(node) = tree.get_node_mut(bg_node) {
                    let _: &mut PaintStyle = node
                        .get_mut_style()
                        .get_mut_paint()
                        .set_cursor(CursorIcon::Default);
                }
            }
        },
        (),
    );
    attach_overlay_escape_handlers(&mut ctx, &[hdr_row, body], state, layer);
    let prev_drawer_open: Cell<bool> = Cell::new(false);
    let prev_drawer_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_dim: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let overlay_label: String = overlay_name.to_string();
    let (drawer_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = EuvOverlayStack::bind_signal(open, &overlay_label, Z_INDEX_DRAWER);
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_drawer_theme.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_overlay()));
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(panel) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_card()))
                            .set_border(Border::new(lg.get_border_width(), lp.get_border()));
                        tree.mark_dirty(panel, DIRTY_PAINT);
                    }
                    for card_id in [inner_col, hdr_row, grabber].into_iter() {
                        if let Some(node) = tree.get_node_mut(card_id) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(lp.get_card()));
                            tree.mark_dirty(card_id, DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(title_node) {
                        let _: &mut TextStyle = node
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(lp.get_foreground());
                        tree.mark_dirty(title_node, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(grabber_pill) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_muted_foreground().with_alpha(128)));
                        tree.mark_dirty(grabber_pill, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let next_z: i32 = st_z.overlay_z_index(layer);
            handle_z.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_z_index() != next_z {
                            let _: &mut LayoutStyle = layout.set_z_index(next_z);
                            tree.mark_dirty(backdrop, DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let next_w: f32 = compute_drawer_width(vp_sig.get().get_width(), side);
            handle_dim.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(panel) {
                        let next_len: Length = Length::Number(next_w);
                        if node.style_ref().get_layout().get_width() != next_len {
                            let _: &mut LayoutStyle =
                                node.get_mut_style().get_mut_layout().set_width(next_len);
                            let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                            tree.mark_dirty(panel, dirty_all);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let next_pad: Edges = drawer_internal_safe_padding(
                safe_sig.get(),
                side,
                kb_vis_sig.get(),
                kb_h_sig.get(),
            );
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(inner_col) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                        tree.mark_dirty(inner_col, dirty_all);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_open: bool = st_vis.is_layer_visible(layer);
            let stack: Vec<OverlayLayer> = st_vis.get_overlay_stack().get();
            let is_buried: bool = !is_open && stack.contains(&layer);
            let was_open: bool = prev_drawer_open.replace(is_open);
            let reduced: bool = is_app_reduced_motion(&st_vis);
            let cur_w: f32 = compute_drawer_width(vp_sig.get_untracked().get_width(), side);
            let offscreen_x: f32 = drawer_offscreen_offset(cur_w, side);
            if is_buried {
                handle_open.with_write(
                    |tree: &mut SceneTree| {
                        animate_drawer_exit(tree, backdrop, panel, offscreen_x, true);
                    },
                    (),
                );
                return;
            }
            if is_open == was_open {
                return;
            }
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if is_open {
                        animate_drawer_enter(tree, backdrop, panel, offscreen_x, reduced);
                    } else {
                        animate_drawer_exit(tree, backdrop, panel, offscreen_x, reduced);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(
                tree,
                &[
                    backdrop,
                    panel,
                    inner_col,
                    hdr_row,
                    title_node,
                    grabber,
                    grabber_pill,
                ],
            );
            tree.attach_scope(backdrop, drawer_scope);
        },
        (),
    );
    backdrop
}

/// Returns `true` when the Files drawer should render as a bottom sheet for compact mobile viewports.
///
/// # Arguments
///
/// - `f32` - Active viewport width in logical pixels.
///
/// # Returns
///
/// - `bool` - `true` on mobile viewports (`WorkspaceViewportMode::Mobile`), `false` on tablet/desktop viewports.
#[must_use]
pub(crate) fn is_mobile_files_bottom_sheet(viewport_width: f32) -> bool {
    AgentClientState::classify_viewport(viewport_width) == WorkspaceViewportMode::Mobile
}

/// Computes the responsive logical height in pixels for the mobile Files bottom sheet (~72% of viewport height).
///
/// # Arguments
///
/// - `f32` - Active viewport height in logical pixels.
///
/// # Returns
///
/// - `f32` - Clamped sheet height leaving safe top backdrop room even on very short viewports.
#[must_use]
pub(crate) fn compute_bottom_sheet_height(viewport_height: f32) -> f32 {
    let vp_h: f32 = if viewport_height.is_finite() {
        viewport_height.max(0.0)
    } else {
        0.0
    };
    if vp_h <= 0.0 {
        return SHELL_BOTTOM_SHEET_MIN_H_PX;
    }
    let max_h: f32 = (vp_h - SHELL_BOTTOM_SHEET_TOP_MARGIN_PX).max(vp_h * 0.5);
    let min_h: f32 = SHELL_BOTTOM_SHEET_MIN_H_PX.min(max_h);
    AgentSafeSync::clamp_f32(vp_h * SHELL_BOTTOM_SHEET_HEIGHT_RATIO, min_h, max_h)
}

/// Computes internal safe-area padding for the mobile Files bottom sheet.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Active platform safe-area insets.
/// - `bool` - Whether the software IME keyboard is currently visible.
/// - `f32` - Software IME keyboard height in logical pixels.
///
/// # Returns
///
/// - `Edges` - Bottom-sheet safe padding preserving left/right/bottom insets without extra top notch gap.
#[must_use]
fn bottom_sheet_safe_padding(
    safe: SafeAreaInsets,
    keyboard_visible: bool,
    keyboard_height: f32,
) -> Edges {
    let kb: f32 = if keyboard_visible {
        keyboard_height.max(0.0)
    } else {
        0.0
    };
    let bottom: f32 = safe.get_bottom().max(0.0).max(kb);
    Edges::new(
        0.0,
        safe.get_right().max(0.0),
        bottom,
        safe.get_left().max(0.0),
    )
}

/// Mounts the responsive Files overlay: a bottom sheet on Mobile viewports (`JustifyContent::End`, 16px top radius, centered drag handle pill, ~72% height, unified scroll, bottom safe area) and a right slide-over drawer on Tablet viewports.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `OverlayLayer` - Logical overlay layer identifier (`OverlayLayer::MobileFilesDrawer`).
/// - `(&str, &str, &str)` - Tuple of `(title, a11y_label, overlay_name)` identifiers.
/// - `NodeId` - Mounted unified-scroll explorer body node.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted responsive Files sheet/drawer portal handle.
#[must_use]
pub(crate) fn mount_responsive_files_drawer(
    state: &AgentClientState,
    layer: OverlayLayer,
    labels: (&str, &str, &str),
    body: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let (title, a11y_label, overlay_name): (&str, &str, &str) = labels;
    let mut ctx: Context = Context::current();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let open: Signal<bool> = state.overlay_signal(layer);
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let kb_vis_sig: Signal<bool> = ctx.get_keyboard_visible();
    let kb_h_sig: Signal<f32> = ctx.get_keyboard_height();
    let init_vp: Size = vp_sig.get_untracked();
    let init_mobile: bool = is_mobile_files_bottom_sheet(init_vp.get_width());
    let init_panel_w: Length = if init_mobile {
        Length::Percent(100.0)
    } else {
        Length::Number(compute_drawer_width(init_vp.get_width(), DrawerSide::Right))
    };
    let init_panel_h: Length = if init_mobile {
        Length::Number(compute_bottom_sheet_height(init_vp.get_height()))
    } else {
        Length::Percent(100.0)
    };
    let init_radius: CornerRadius = if init_mobile {
        CornerRadius::new(
            SHELL_BOTTOM_SHEET_TOP_RADIUS_PX,
            SHELL_BOTTOM_SHEET_TOP_RADIUS_PX,
            0.0,
            0.0,
        )
    } else {
        CornerRadius::all(0.0)
    };
    let init_inner_pad: Edges = if init_mobile {
        bottom_sheet_safe_padding(
            safe_sig.get_untracked(),
            kb_vis_sig.get_untracked(),
            kb_h_sig.get_untracked(),
        )
    } else {
        drawer_internal_safe_padding(
            safe_sig.get_untracked(),
            DrawerSide::Right,
            kb_vis_sig.get_untracked(),
            kb_h_sig.get_untracked(),
        )
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_body()))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(SPACE_XS, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(pal.get_card())
        Flex::Shrink(FlexFactor::None)
    };
    let title_owned: String = title.to_string();
    let mut title_node: NodeId = NodeId::default();
    let hdr_row: NodeId = view! {
        row {
            style: hdr_style
            text {
                node_ref: title_node
                style: title_style
                { title_owned }
            }
        }
    };
    let hdr_div: NodeId = view! {
        EuvDivider {
            tokens: init_tok
        }
    };
    let handle_bar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(SHELL_BOTTOM_SHEET_HANDLE_BAR_H_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(pal.get_card())
        Flex::Shrink(FlexFactor::None)
        if init_mobile { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
        Interact::Cursor(CursorIcon::NsResize)
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
    };
    let handle_pill_style: Style = style! {
        Width::Size(Length::Number(SHELL_BOTTOM_SHEET_HANDLE_W_PX))
        Height::Size(Length::Number(SHELL_BOTTOM_SHEET_HANDLE_H_PX))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Paint::Background(pal.get_muted_foreground().with_alpha(140))
        Interact::PointerEvents(PointerEvents::None)
    };
    let mut handle_pill: NodeId = NodeId::default();
    let drawer_loc: AppLocale = state.active_locale_untracked();
    let handle_bar: NodeId = view! {
        row {
            style: handle_bar_style
            role: A11yRole::Group
            a11y_label: t(drawer_loc, I18N_KEY_SHELL_A11Y_BOTTOM_SHEET_HANDLE).to_string()
            view {
                node_ref: handle_pill
                style: handle_pill_style
            }
        }
    };
    let side_grabber_style: Style = style! {
        Width::Size(Length::Number(SHELL_DRAWER_GRABBER_WIDTH_PX))
        Height::Size(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Row)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(pal.get_card())
        if init_mobile { Layout::Display(Display::None) } else { Layout::Display(Display::Flex) }
        Interact::Cursor(CursorIcon::ColResize)
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
    };
    let side_grabber_pill_style: Style = style! {
        Width::Size(Length::Number(SHELL_DRAWER_GRABBER_PILL_W_PX))
        Height::Size(Length::Number(SHELL_DRAWER_GRABBER_PILL_H_PX))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Paint::Background(pal.get_muted_foreground().with_alpha(128))
        Interact::PointerEvents(PointerEvents::None)
    };
    let mut side_grabber_pill: NodeId = NodeId::default();
    let side_grabber: NodeId = view! {
        row {
            style: side_grabber_style
            view {
                node_ref: side_grabber_pill
                style: side_grabber_pill_style
            }
        }
    };
    let body_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    let inner_col_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Height::Min(Length::Number(0.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(init_inner_pad)
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_card())
        Layout::Overflow(Overflow::Hidden)
    };
    let panel_style: Style = style! {
        Width::Size(init_panel_w)
        Height::Size(init_panel_h)
        if init_mobile { Flex::Direction(FlexDirection::Column) } else { Flex::Direction(FlexDirection::Row) }
        Flex::AlignItems(AlignItems::Stretch)
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::CornerRadius(init_radius)
        Layout::Overflow(Overflow::Hidden)
    };
    let portal_style: Style = style! {
        if init_mobile { Flex::Direction(FlexDirection::Column) } else { Flex::Direction(FlexDirection::Row) }
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::JustifyContent(JustifyContent::End)
        Flex::AlignItems(AlignItems::Stretch)
        Paint::Background(pal.get_overlay())
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_DRAWER))
        Layout::Display(Display::None)
    };
    let mut inner_col: NodeId = NodeId::default();
    let mut panel: NodeId = NodeId::default();
    let a11y_owned: String = a11y_label.to_string();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            column {
                node_ref: panel
                style: panel_style
                role: A11yRole::Dialog
                a11y_label: a11y_owned
                { side_grabber }
                column {
                    node_ref: inner_col
                    style: inner_col_style
                    { handle_bar }
                    { hdr_row }
                    { hdr_div }
                    column {
                        style: body_wrap_style
                        { body }
                    }
                }
            }
        }
    };
    let swipe_armed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let swipe_dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let swipe_moved: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let swipe_start_x: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let swipe_start_y: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    for target_node in [handle_bar, hdr_row, side_grabber, panel, backdrop].into_iter() {
        let is_mobile_sheet_drag_zone: bool =
            target_node == handle_bar || target_node == hdr_row || target_node == backdrop;
        let armed_down: Rc<Cell<bool>> = Rc::clone(&swipe_armed);
        let drag_down: Rc<Cell<bool>> = Rc::clone(&swipe_dragging);
        let moved_down: Rc<Cell<bool>> = Rc::clone(&swipe_moved);
        let sx_down: Rc<Cell<f32>> = Rc::clone(&swipe_start_x);
        let sy_down: Rc<Cell<f32>> = Rc::clone(&swipe_start_y);
        let h_down: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_down(target_node, move |ev: &Event| {
            if let EventKind::PointerDown(pt) = ev.get_kind() {
                let mobile_sheet: bool =
                    is_mobile_files_bottom_sheet(vp_sig.get_untracked().get_width());
                if mobile_sheet && !is_mobile_sheet_drag_zone {
                    armed_down.set(false);
                    return;
                }
                armed_down.set(true);
                drag_down.set(false);
                moved_down.set(false);
                sx_down.set(pt.get_x());
                sy_down.set(pt.get_y());
                if target_node == handle_bar || target_node == side_grabber {
                    h_down.with_write(
                        |tree: &mut SceneTree| {
                            tree.cancel_subtree_transitions(backdrop);
                        },
                        (),
                    );
                }
            }
        });
        let armed_move: Rc<Cell<bool>> = Rc::clone(&swipe_armed);
        let drag_move: Rc<Cell<bool>> = Rc::clone(&swipe_dragging);
        let moved_move: Rc<Cell<bool>> = Rc::clone(&swipe_moved);
        let sx_move: Rc<Cell<f32>> = Rc::clone(&swipe_start_x);
        let sy_move: Rc<Cell<f32>> = Rc::clone(&swipe_start_y);
        let h_move: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_move(target_node, move |ev: &Event| {
            if !armed_move.get() {
                return;
            }
            if let EventKind::PointerMove(pt) = ev.get_kind() {
                let dx: f32 = pt.get_x() - sx_move.get();
                let dy: f32 = pt.get_y() - sy_move.get();
                let vp: Size = vp_sig.get_untracked();
                let mobile_sheet: bool = is_mobile_files_bottom_sheet(vp.get_width());
                if mobile_sheet {
                    if !drag_move.get() {
                        if dy >= SHELL_SWIPE_DRAG_START_PX && dy > dx.abs() * SHELL_SWIPE_DIR_RATIO
                        {
                            drag_move.set(true);
                            moved_move.set(true);
                        } else {
                            return;
                        }
                    }
                    let sheet_h: f32 = compute_bottom_sheet_height(vp.get_height());
                    let ty: f32 = AgentSafeSync::clamp_f32(dy, 0.0, sheet_h);
                    h_move.with_write(
                        |tree: &mut SceneTree| {
                            tree.cancel_subtree_transitions(backdrop);
                            if let Some(node) = tree.get_node_mut(panel) {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::new(0.0, ty, 1.0, 1.0, 0.0));
                                tree.mark_dirty(panel, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                } else {
                    if !drag_move.get() {
                        if dy.abs() >= SHELL_SWIPE_VERTICAL_LOCK_PX && dy.abs() > dx.abs() {
                            armed_move.set(false);
                            return;
                        }
                        if dx.abs() >= SHELL_SWIPE_DRAG_START_PX
                            && dx.abs() > dy.abs() * SHELL_SWIPE_DIR_RATIO
                        {
                            drag_move.set(true);
                            moved_move.set(true);
                        } else {
                            return;
                        }
                    }
                    let def_w: f32 = compute_drawer_width(vp.get_width(), DrawerSide::Right);
                    let tx: f32 = AgentSafeSync::clamp_f32(dx, 0.0, def_w);
                    h_move.with_write(
                        |tree: &mut SceneTree| {
                            tree.cancel_subtree_transitions(backdrop);
                            if let Some(node) = tree.get_node_mut(panel) {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::new(tx, 0.0, 1.0, 1.0, 0.0));
                                tree.mark_dirty(panel, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            }
        });
        let armed_up: Rc<Cell<bool>> = Rc::clone(&swipe_armed);
        let drag_up: Rc<Cell<bool>> = Rc::clone(&swipe_dragging);
        let moved_up: Rc<Cell<bool>> = Rc::clone(&swipe_moved);
        let sx_up: Rc<Cell<f32>> = Rc::clone(&swipe_start_x);
        let sy_up: Rc<Cell<f32>> = Rc::clone(&swipe_start_y);
        let h_up: SceneHandle = ctx.get_scene().clone();
        let st_up: AgentClientState = state.clone();
        ctx.on_pointer_up(target_node, move |ev: &Event| {
            let was_armed: bool = armed_up.replace(false);
            let was_dragging: bool = drag_up.replace(false);
            let was_moved: bool = moved_up.replace(false);
            if !was_armed {
                return;
            }
            let (dx, dy): (f32, f32) = match ev.get_kind() {
                EventKind::PointerUp(pt) => (pt.get_x() - sx_up.get(), pt.get_y() - sy_up.get()),
                _ => (0.0, 0.0),
            };
            let vp: Size = vp_sig.get_untracked();
            let mobile_sheet: bool = is_mobile_files_bottom_sheet(vp.get_width());
            let tap_backdrop: bool = target_node == backdrop
                && !was_dragging
                && !was_moved
                && ev.get_target() == backdrop;
            let swipe_dismiss: bool = if mobile_sheet {
                dy >= SHELL_DRAWER_COLLAPSE_THRESHOLD_PX && dy > dx.abs()
            } else {
                dx >= SHELL_DRAWER_COLLAPSE_THRESHOLD_PX || is_horizontal_swipe_trigger(dx, dy, 1.0)
            };
            if tap_backdrop || swipe_dismiss {
                st_up.close_overlay(layer);
            } else if was_dragging {
                let reduced: bool = is_app_reduced_motion(&st_up);
                h_up.with_write(
                    |tree: &mut SceneTree| {
                        animate_drawer_snap_back(tree, backdrop, panel, reduced);
                    },
                    (),
                );
            }
        });
        let armed_cancel: Rc<Cell<bool>> = Rc::clone(&swipe_armed);
        let drag_cancel: Rc<Cell<bool>> = Rc::clone(&swipe_dragging);
        let moved_cancel: Rc<Cell<bool>> = Rc::clone(&swipe_moved);
        let h_cancel: SceneHandle = ctx.get_scene().clone();
        let st_cancel: AgentClientState = state.clone();
        ctx.on_pointer_cancel(target_node, move |_: &Event| {
            armed_cancel.set(false);
            moved_cancel.set(false);
            if drag_cancel.replace(false) {
                let reduced: bool = is_app_reduced_motion(&st_cancel);
                h_cancel.with_write(
                    |tree: &mut SceneTree| {
                        animate_drawer_snap_back(tree, backdrop, panel, reduced);
                    },
                    (),
                );
            }
        });
    }
    attach_overlay_escape_handlers(&mut ctx, &[handle_bar, hdr_row, body], state, layer);
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for bg_node in [panel, backdrop].into_iter() {
                if let Some(node) = tree.get_node_mut(bg_node) {
                    let _: &mut PaintStyle = node
                        .get_mut_style()
                        .get_mut_paint()
                        .set_cursor(CursorIcon::Default);
                }
            }
        },
        (),
    );
    let prev_open: Cell<bool> = Cell::new(false);
    let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_layout: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let overlay_label: String = overlay_name.to_string();
    let (sheet_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = EuvOverlayStack::bind_signal(open, &overlay_label, Z_INDEX_DRAWER);
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_theme.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_overlay()));
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(panel) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_card()))
                            .set_border(Border::new(lg.get_border_width(), lp.get_border()));
                        tree.mark_dirty(panel, DIRTY_PAINT);
                    }
                    for card_id in [inner_col, hdr_row, handle_bar, side_grabber].into_iter() {
                        if let Some(node) = tree.get_node_mut(card_id) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(lp.get_card()));
                            tree.mark_dirty(card_id, DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(title_node) {
                        let _: &mut TextStyle = node
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(lp.get_foreground());
                        tree.mark_dirty(title_node, DIRTY_PAINT);
                    }
                    for pill_id in [handle_pill, side_grabber_pill].into_iter() {
                        if let Some(node) = tree.get_node_mut(pill_id) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(lp.get_muted_foreground().with_alpha(140)));
                            tree.mark_dirty(pill_id, DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let next_z: i32 = st_z.overlay_z_index(layer);
            handle_z.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_z_index() != next_z {
                            let _: &mut LayoutStyle = layout.set_z_index(next_z);
                            tree.mark_dirty(backdrop, DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let vp: Size = vp_sig.get();
            let safe: SafeAreaInsets = safe_sig.get();
            let kb_vis: bool = kb_vis_sig.get();
            let kb_h: f32 = kb_h_sig.get();
            let mobile_sheet: bool = is_mobile_files_bottom_sheet(vp.get_width());
            let next_dir: FlexDirection = if mobile_sheet {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            };
            let next_w: Length = if mobile_sheet {
                Length::Percent(100.0)
            } else {
                Length::Number(compute_drawer_width(vp.get_width(), DrawerSide::Right))
            };
            let next_h: Length = if mobile_sheet {
                Length::Number(compute_bottom_sheet_height(vp.get_height()))
            } else {
                Length::Percent(100.0)
            };
            let next_rad: CornerRadius = if mobile_sheet {
                CornerRadius::new(
                    SHELL_BOTTOM_SHEET_TOP_RADIUS_PX,
                    SHELL_BOTTOM_SHEET_TOP_RADIUS_PX,
                    0.0,
                    0.0,
                )
            } else {
                CornerRadius::all(0.0)
            };
            let next_pad: Edges = if mobile_sheet {
                bottom_sheet_safe_padding(safe, kb_vis, kb_h)
            } else {
                drawer_internal_safe_padding(safe, DrawerSide::Right, kb_vis, kb_h)
            };
            let handle_disp: Display = if mobile_sheet {
                Display::Flex
            } else {
                Display::None
            };
            let grabber_disp: Display = if mobile_sheet {
                Display::None
            } else {
                Display::Flex
            };
            handle_layout.with_write(
                |tree: &mut SceneTree| {
                    let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_flex_direction(next_dir)
                            .set_justify_content(JustifyContent::End);
                        tree.mark_dirty(backdrop, dirty_all);
                    }
                    if let Some(node) = tree.get_node_mut(panel) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_flex_direction(next_dir)
                            .set_width(next_w)
                            .set_height(next_h);
                        let _: &mut PaintStyle =
                            node.get_mut_style().get_mut_paint().set_radius(next_rad);
                        tree.mark_dirty(panel, dirty_all);
                    }
                    if let Some(node) = tree.get_node_mut(handle_bar) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(handle_disp);
                        tree.mark_dirty(handle_bar, dirty_all);
                    }
                    if let Some(node) = tree.get_node_mut(side_grabber) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(grabber_disp);
                        tree.mark_dirty(side_grabber, dirty_all);
                    }
                    if let Some(node) = tree.get_node_mut(inner_col) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(inner_col, dirty_all);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_open: bool = st_vis.is_layer_visible(layer);
            let stack: Vec<OverlayLayer> = st_vis.get_overlay_stack().get();
            let vp: Size = vp_sig.get_untracked();
            let mobile_sheet: bool = is_mobile_files_bottom_sheet(vp.get_width());
            let covered_by_mobile_code: bool =
                mobile_sheet && stack.last().copied() == Some(OverlayLayer::CodeViewer);
            let render_open: bool = is_open && !covered_by_mobile_code;
            let is_buried: bool = !render_open && stack.contains(&layer);
            let was_open: bool = prev_open.replace(render_open);
            let reduced: bool = is_app_reduced_motion(&st_vis);
            let cur_w: f32 = compute_drawer_width(vp.get_width(), DrawerSide::Right);
            let offscreen_x: f32 = drawer_offscreen_offset(cur_w, DrawerSide::Right);
            if is_buried {
                handle_open.with_write(
                    |tree: &mut SceneTree| {
                        if mobile_sheet {
                            animate_bottom_sheet_exit(tree, backdrop, panel, true);
                        } else {
                            animate_drawer_exit(tree, backdrop, panel, offscreen_x, true);
                        }
                    },
                    (),
                );
                return;
            }
            if render_open == was_open {
                return;
            }
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if mobile_sheet {
                        if render_open {
                            animate_bottom_sheet_enter(tree, backdrop, panel, reduced);
                        } else {
                            animate_bottom_sheet_exit(tree, backdrop, panel, reduced);
                        }
                    } else if render_open {
                        animate_drawer_enter(tree, backdrop, panel, offscreen_x, reduced);
                    } else {
                        animate_drawer_exit(tree, backdrop, panel, offscreen_x, reduced);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(
                tree,
                &[
                    backdrop,
                    panel,
                    inner_col,
                    hdr_row,
                    title_node,
                    handle_bar,
                    handle_pill,
                    side_grabber,
                    side_grabber_pill,
                ],
            );
            tree.attach_scope(backdrop, sheet_scope);
        },
        (),
    );
    backdrop
}

/// Mounts the canonical left-anchored slide-over Conversation History & Navigation drawer for Tablet and Mobile viewports.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted stack-managed left slide-over drawer portal handle.
#[must_use]
pub(crate) fn mount_tablet_history_drawer(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let loc: AppLocale = state.active_locale_untracked();
    let history_body: NodeId = view! {
        HistoryPane {
            state: state.clone()
            tokens: init_tok
        }
    };
    mount_slide_over_drawer(
        state,
        OverlayLayer::TabletHistoryDrawer,
        DrawerSide::Left,
        (
            t(loc, I18N_KEY_SHELL_DRAWER_HISTORY),
            t(loc, I18N_KEY_SHELL_DRAWER_HISTORY),
            SHELL_OVERLAY_TABLET_HISTORY,
        ),
        history_body,
        init_tok,
    )
}

/// Attaches an in-place live theme remapping scope to `target_node` so Light/Dark and all 17 schemes update instantaneously.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `NodeId` - Root node of the subtree to keep theme-synchronized.
/// - `ThemeTokens` - Initial tokens used when mounting `target_node`.
pub(crate) fn attach_live_theme_remap(
    state: &AgentClientState,
    target_node: NodeId,
    initial_tokens: ThemeTokens,
) {
    let ctx: Context = Context::current();
    let theme_sig: Memo<ThemeTokens> = state.get_theme().get_tokens();
    let prev_tok: Rc<Cell<ThemeTokens>> = Rc::new(Cell::new(initial_tokens));
    let remap_ctx: Context = ctx.clone();
    let (theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_tok: ThemeTokens = theme_sig.get();
            let old_tok: ThemeTokens = prev_tok.replace(next_tok);
            if old_tok == next_tok {
                return;
            }
            remap_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    UiThemeState::remap_subtree_in_place(tree, target_node, old_tok, next_tok);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(target_node, theme_scope);
        },
        (),
    );
}

/// Navigates immediately back to the primary Chat home screen and dismisses any open sidebar or files drawer.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
fn navigate_home_to_chat(state: &AgentClientState) {
    state.select_plugin_view(VIEW_ID_CORE_CHAT);
    let _: bool = state
        .get_mobile_pane()
        .set_if_changed(MobileWorkspacePane::Chat);
    let _: bool = state.get_route_stack().set_if_changed(Vec::new());
    state.close_overlay(OverlayLayer::TabletHistoryDrawer);
    state.close_overlay(OverlayLayer::MobileFilesDrawer);
    state.close_overlay(OverlayLayer::CodeViewer);
}

/// Paints a compiled-in pure-Rust GPU vector desktop monitor icon representing a paired remote PC.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Active foreground or accent stroke color.
pub(crate) fn draw_remote_pc_monitor_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let bx: f32 = bounds.get_x();
    let by: f32 = bounds.get_y();
    let bw: f32 = bounds.get_width().max(8.0);
    let bh: f32 = bounds.get_height().max(8.0);
    let stroke: f32 = (bw.min(bh) * 0.11).clamp(1.2, 1.8);
    let screen_w: f32 = (bw - 2.0).max(6.0);
    let screen_h: f32 = (bh * 0.62).max(5.0);
    let screen_x: f32 = bx + 1.0;
    let screen_y: f32 = by + 1.0;
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(screen_x, screen_y, screen_w, screen_h),
        color: color.with_alpha(30),
        radius: CornerRadius::all(1.8),
        border: Border::new(stroke, color),
    });
    let cx: f32 = bx + bw * 0.5;
    let neck_top: f32 = screen_y + screen_h;
    let base_y: f32 = by + bh - 1.5;
    dl.push(DrawCommand::Line {
        from: Point::new(cx, neck_top),
        to: Point::new(cx, base_y),
        color,
        width: stroke,
    });
    let base_half: f32 = (bw * 0.28).max(2.6);
    dl.push(DrawCommand::Line {
        from: Point::new(cx - base_half, base_y),
        to: Point::new(cx + base_half, base_y),
        color,
        width: stroke,
    });
}

/// Paints a compiled-in pure-Rust GPU vector QR viewfinder icon for pairing a new PC.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Active foreground color.
fn draw_qr_scan_glyph(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let bx: f32 = bounds.get_x();
    let by: f32 = bounds.get_y();
    let bw: f32 = bounds.get_width().max(8.0);
    let bh: f32 = bounds.get_height().max(8.0);
    let stroke: f32 = (bw.min(bh) * 0.11).clamp(1.2, 1.8);
    let cell: f32 = (bw.min(bh) * 0.34).max(3.2);
    let pad: f32 = 1.2;
    let rx: f32 = bx + bw - pad - cell;
    let by_bot: f32 = by + bh - pad - cell;
    for &(qx, qy) in [(bx + pad, by + pad), (rx, by + pad), (bx + pad, by_bot)].iter() {
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(qx, qy, cell, cell),
            color: color.with_alpha(28),
            radius: CornerRadius::all(1.0),
            border: Border::new(stroke, color),
        });
    }
    let dot_s: f32 = (cell * 0.48).max(1.8);
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(rx + cell * 0.12, by_bot + cell * 0.12, dot_s, dot_s),
        color,
        radius: CornerRadius::all(0.6),
        border: Border::default(),
    });
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(rx + cell * 0.56, by_bot + cell * 0.56, dot_s, dot_s),
        color,
        radius: CornerRadius::all(0.6),
        border: Border::default(),
    });
}

/// Mounts the animated `+` New Chat Target Picker overlay allowing mobile and desktop users to start a new chat locally or proxied onto any paired remote PC.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted reactive portal overlay handle.
#[must_use]
fn mount_new_chat_target_picker_overlay(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mut ctx: Context = Context::current();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let open_sig: Signal<bool> = state.get_new_chat_target_picker_open();
    let paired_sig: Signal<Vec<PairedPcProfile>> = state.get_paired_pcs();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0) + SPACE_MD,
        init_safe.get_right().max(0.0) + SPACE_MD,
        init_safe.get_bottom().max(0.0) + SPACE_MD,
        init_safe.get_left().max(0.0) + SPACE_MD,
    );
    let picker_ever_opened: Signal<bool> = Signal::new(open_sig.get_untracked());
    let st_build: AgentClientState = state.clone();
    let build_picker_card = move || -> Vec<NodeId> {
        if !picker_ever_opened.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let pcs: Vec<PairedPcProfile> = paired_sig.get();
        let picker_close_sz: f32 = shell_modal_close_btn_size_px(
            Context::current()
                .get_viewport_size()
                .get_untracked()
                .get_width(),
        );
        let st_close: AgentClientState = st_build.clone();
        let picker_loc_btn: AppLocale = st_build.active_locale_untracked();
        let close_btn: NodeId = mount_icon_action_btn(
            AppIconGlyph::Close,
            t(picker_loc_btn, I18N_KEY_SHELL_A11Y_PICKER_CLOSE),
            picker_close_sz,
            live_tok,
            move |_: &Event| {
                let _: bool = st_close
                    .get_new_chat_target_picker_open()
                    .set_if_changed(false);
            },
        );
        let title_style: Style = style! {
            Text::Size(Length::Number(lg.get_font_body() + 1.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_foreground())
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let hdr_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
            Paint::Background(lp.get_card())
            Flex::Shrink(FlexFactor::None)
        };
        let picker_loc: AppLocale = st_build.get_active_locale().get();
        let hdr_row: NodeId = view! {
            row {
                style: hdr_style
                text {
                    style: title_style
                    { t(picker_loc, I18N_KEY_SHELL_PICKER_TITLE) }
                }
                { close_btn }
            }
        };
        let top_div: NodeId = view! {
            EuvDivider {
                tokens: live_tok
            }
        };
        let opt_radius: f32 = lg.get_radius_md();
        let opt_border_w: f32 = lg.get_border_width();
        let opt_border_col: Color = lp.get_border();
        let icon_box_bg: Color = lp.get_muted();
        let icon_fg: Color = lp.get_foreground();
        let pri_fg: Color = lp.get_primary();
        let mut option_nodes: Vec<NodeId> = Vec::with_capacity(pcs.len() + 1);
        let local_icon_style: Style = style! {
            Width::Size(Length::Number(SHELL_PICKER_ICON_PX))
            Height::Size(Length::Number(SHELL_PICKER_ICON_PX))
            Interact::PointerEvents(PointerEvents::None)
        };
        let local_box_style: Style = style! {
            Width::Size(Length::Number(SHELL_PICKER_ICON_BOX_PX))
            Height::Size(Length::Number(SHELL_PICKER_ICON_BOX_PX))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Paint::Background(icon_box_bg)
            Paint::Radius(Length::Number(lg.get_radius_sm()))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let local_title_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Interact::PointerEvents(PointerEvents::None)
        };
        let local_sub_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Color(lp.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Interact::PointerEvents(PointerEvents::None)
        };
        let text_col_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(2.0))
            Interact::PointerEvents(PointerEvents::None)
        };
        let opt_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(SHELL_PICKER_ROW_H_PX))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
            Paint::Background(COLOR_TRANSPARENT)
            Paint::Border(Border::new(opt_border_w, opt_border_col))
            Paint::Radius(Length::Number(opt_radius))
            Layout::Overflow(Overflow::Hidden)
            Flex::Shrink(FlexFactor::None)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let opt_hover_paint: PaintStyle = style! {
            Paint::Background(lp.get_accent())
            Paint::Border(Border::new(opt_border_w, opt_border_col))
            Paint::Radius(Length::Number(opt_radius))
        }
        .get_paint();
        let st_local: AgentClientState = st_build.clone();
        let on_local = move |_: &Event| {
            let _: String = st_local.create_new_thread_with_target(ThreadExecutionTarget::Local);
            navigate_home_to_chat(&st_local);
        };
        let paint_cpu = move |bounds: Rect, dl: &mut DisplayList| {
            draw_app_icon_glyph(AppIconGlyph::Cpu, bounds, dl, icon_fg);
        };
        let local_title_txt: &str = t(picker_loc, I18N_KEY_SHELL_PICKER_LOCAL_TITLE);
        let local_sub_txt: &str = t(picker_loc, I18N_KEY_SHELL_PICKER_LOCAL_SUB);
        let local_row: NodeId = view! {
            row {
                style: opt_row_style
                role: A11yRole::Button
                a11y_label: local_title_txt.to_string()
                on_click: on_local
                row {
                    style: local_box_style
                    canvas {
                        style: local_icon_style
                        painter: paint_cpu
                    }
                }
                column {
                    style: text_col_style
                    text {
                        style: local_title_style
                        { local_title_txt }
                    }
                    text {
                        style: local_sub_style
                        { local_sub_txt }
                    }
                }
            }
        };
        let cur_ctx: Context = Context::current();
        cur_ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(local_row) {
                    let _: &mut SceneNode = node.set_hover_style(Some(opt_hover_paint));
                }
            },
            (),
        );
        option_nodes.push(local_row);
        let health_snap: BTreeMap<String, bool> = st_build.get_remote_peer_health().get();
        for pc in pcs.into_iter() {
            let pc_id: String = pc.get_id().clone();
            let pc_name: String = pc.get_name().clone();
            let ws_name: String = pc.get_workspace_name().clone();
            let subtitle: String = if ws_name.trim().is_empty() {
                pc.get_endpoint_url().clone()
            } else {
                I18nLabels::workspace_display_name(picker_loc, &ws_name)
            };
            let is_online: bool = health_snap
                .get(pc_id.as_str())
                .copied()
                .unwrap_or_else(|| pc.get_online());
            let dot_col: Color = if is_online {
                lp.get_success()
            } else {
                lp.get_muted_foreground()
            };
            let pc_box_bg: Color = ThemeTokens::blend_over(pri_fg.with_alpha(28), lp.get_card());
            let pc_icon_fg: Color = lp.readable_foreground_with(pri_fg, pc_box_bg);
            let pc_box_style: Style = style! {
                Width::Size(Length::Number(SHELL_PICKER_ICON_BOX_PX))
                Height::Size(Length::Number(SHELL_PICKER_ICON_BOX_PX))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Paint::Background(pc_box_bg)
                Paint::Radius(Length::Number(lg.get_radius_sm()))
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let pc_dot_style: Style = style! {
                Width::Size(Length::Number(SHELL_PICKER_DOT_PX))
                Height::Size(Length::Number(SHELL_PICKER_DOT_PX))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(dot_col)
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let name_line_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Interact::PointerEvents(PointerEvents::None)
            };
            let st_pc: AgentClientState = st_build.clone();
            let click_pc_id: String = pc_id;
            let click_pc_name: String = pc_name.clone();
            let on_pc = move |_: &Event| {
                let _: String =
                    st_pc.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
                        pc_id: click_pc_id.clone(),
                        pc_name: click_pc_name.clone(),
                    });
                navigate_home_to_chat(&st_pc);
            };
            let paint_pc = move |bounds: Rect, dl: &mut DisplayList| {
                draw_remote_pc_monitor_icon(bounds, dl, pc_icon_fg);
            };
            let pc_a11y: String =
                format!("{} {pc_name}", t(picker_loc, I18N_KEY_SHELL_BTN_NEW_CHAT));
            let pc_row: NodeId = view! {
                row {
                    style: opt_row_style
                    role: A11yRole::Button
                    a11y_label: pc_a11y
                    on_click: on_pc
                    row {
                        style: pc_box_style
                        canvas {
                            style: local_icon_style
                            painter: paint_pc
                        }
                    }
                    column {
                        style: text_col_style
                        row {
                            style: name_line_style
                            view {
                                style: pc_dot_style
                            }
                            text {
                                style: local_title_style
                                { pc_name }
                            }
                        }
                        text {
                            style: local_sub_style
                            { subtitle }
                        }
                    }
                }
            };
            cur_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(pc_row) {
                        let _: &mut SceneNode = node.set_hover_style(Some(opt_hover_paint));
                    }
                },
                (),
            );
            option_nodes.push(pc_row);
        }
        let options_list_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::all(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        };
        let options_scroll_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::One)
            Height::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Layout::Overflow(Overflow::Scroll)
            Interact::StopScroll(Toggle::On)
        };
        let mut options_col: NodeId = NodeId::default();
        let options_scroll: NodeId = view! {
            scroll {
                style: options_scroll_style
                column {
                    node_ref: options_col
                    style: options_list_style
                }
            }
        };
        cur_ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_children(options_col, &option_nodes);
            },
            (),
        );
        let bot_div: NodeId = view! {
            EuvDivider {
                tokens: live_tok
            }
        };
        let footer_btn_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(SHELL_PICKER_FOOTER_H_PX))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
            Paint::Background(lp.get_muted())
            Paint::Border(Border::new(opt_border_w, opt_border_col))
            Paint::Radius(Length::Number(opt_radius))
            Interact::Cursor(CursorIcon::Pointer)
            Flex::Shrink(FlexFactor::None)
        };
        let footer_hover_paint: PaintStyle = style! {
            Paint::Background(lp.get_accent())
            Paint::Border(Border::new(opt_border_w, opt_border_col))
            Paint::Radius(Length::Number(opt_radius))
        }
        .get_paint();
        let footer_lbl_style: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(lp.get_foreground())
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let paint_qr_icon = move |bounds: Rect, dl: &mut DisplayList| {
            draw_qr_scan_glyph(bounds, dl, icon_fg);
        };
        let st_pair_new: AgentClientState = st_build.clone();
        let on_pair_new = move |_: &Event| {
            let _: bool = st_pair_new
                .get_new_chat_target_picker_open()
                .set_if_changed(false);
            st_pair_new.close_overlay(OverlayLayer::TabletHistoryDrawer);
            st_pair_new.select_plugin_view(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS);
            st_pair_new.scan_qr_to_pair_pc();
        };
        let pair_new_lbl: &str = t(picker_loc, I18N_KEY_SHELL_PICKER_PAIR_NEW);
        let pair_new_btn: NodeId = view! {
            row {
                style: footer_btn_style
                role: A11yRole::Button
                a11y_label: pair_new_lbl.to_string()
                on_click: on_pair_new
                canvas {
                    style: local_icon_style
                    painter: paint_qr_icon
                }
                text {
                    style: footer_lbl_style
                    { pair_new_lbl }
                }
            }
        };
        let footer_wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_SM))
            Paint::Background(lp.get_card())
            Flex::Shrink(FlexFactor::None)
        };
        let footer_wrap: NodeId = view! {
            column {
                style: footer_wrap_style
                { pair_new_btn }
            }
        };
        let st_esc: AgentClientState = st_build.clone();
        let on_esc = move |ev: &Event| {
            if let EventKind::KeyDown(KeyCode::Escape, _) = ev.get_kind() {
                let _: bool = st_esc
                    .get_new_chat_target_picker_open()
                    .set_if_changed(false);
            }
        };
        let card_style: Style = style! {
            Width::Size(Length::Percent(92.0))
            Width::Max(Length::Number(SHELL_PICKER_MAX_W_PX))
            Height::Max(Length::Percent(76.0))
            Flex::Direction(FlexDirection::Column)
            Paint::Background(lp.get_card())
            Paint::Border(Border::new(opt_border_w, opt_border_col))
            Paint::Radius(Length::Number(lg.get_radius_xl()))
            Layout::Overflow(Overflow::Hidden)
        };
        let card_node: NodeId = view! {
            column {
                style: card_style
                role: A11yRole::Dialog
                a11y_label: t(picker_loc_btn, I18N_KEY_SHELL_A11Y_PICKER_DIALOG).to_string()
                on_key: on_esc
                { hdr_row }
                { top_div }
                { options_scroll }
                { bot_div }
                { footer_wrap }
            }
        };
        cur_ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(pair_new_btn) {
                    let _: &mut SceneNode = node.set_hover_style(Some(footer_hover_paint));
                }
                let mut stack: Vec<NodeId> = vec![card_node];
                while let Some(nid) = stack.pop() {
                    tree.set_theme_owned(nid, true);
                    for child in tree.children_iter(nid) {
                        stack.push(child);
                    }
                }
            },
            (),
        );
        vec![card_node]
    };
    let dismiss_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
    };
    let portal_style: Style = style! {
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(init_pad)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(pal.get_overlay())
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL + 20))
        Layout::Display(Display::None)
    };
    let mut dismiss_wrap: NodeId = NodeId::default();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            column {
                node_ref: dismiss_wrap
                style: dismiss_wrap_style
                bind_children: build_picker_card
            }
        }
    };
    let st_dismiss: AgentClientState = state.clone();
    ctx.on_click(dismiss_wrap, move |ui_event: &Event| {
        if ui_event.get_target() == dismiss_wrap {
            let _: bool = st_dismiss
                .get_new_chat_target_picker_open()
                .set_if_changed(false);
        }
    });
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let prev_picker_open: Cell<bool> = Cell::new(false);
    let st_picker_vis: AgentClientState = state.clone();
    let (picker_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let is_open: bool = open_sig.get();
            if is_open {
                let _: bool = picker_ever_opened.set_if_changed(true);
            }
            let was_open: bool = prev_picker_open.replace(is_open);
            if is_open == was_open {
                return;
            }
            let reduced: bool = is_app_reduced_motion(&st_picker_vis);
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    let target_card: NodeId = tree
                        .children_vec(dismiss_wrap)
                        .first()
                        .copied()
                        .unwrap_or(dismiss_wrap);
                    if is_open {
                        animate_modal_enter(tree, backdrop, target_card, reduced);
                    } else {
                        animate_modal_exit(tree, backdrop, target_card, reduced);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            let lp: ThemePalette = live_tok.get_palette();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_overlay()));
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = Edges::new(
                safe.get_top().max(0.0) + SPACE_MD,
                safe.get_right().max(0.0) + SPACE_MD,
                safe.get_bottom().max(0.0) + SPACE_MD,
                safe.get_left().max(0.0) + SPACE_MD,
            );
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(backdrop, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[backdrop, dismiss_wrap]);
            tree.attach_scope(backdrop, picker_scope);
        },
        (),
    );
    backdrop
}

/// Mounts one interactive action row inside the top header overflow (`⋯`) popover menu.
///
/// # Arguments
///
/// - `AppIconGlyph` - Leading vector icon glyph for the action.
/// - `&str` - Visible row label text.
/// - `&str` - Accessible button label matching the action constant.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click handler closure executed when the row is activated.
///
/// # Returns
///
/// - `NodeId` - Mounted overflow menu item row handle.
#[must_use]
fn mount_header_overflow_item<F>(
    glyph: AppIconGlyph,
    label_text: &str,
    a11y_label: &str,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let idle: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, false, false);
    let hov: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, true, false);
    let icon_fg: Color = pal.get_foreground();
    let icon_style: Style = style! {
        Width::Size(Length::Number(SHELL_TOPBAR_ICON_PX))
        Height::Size(Length::Number(SHELL_TOPBAR_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let text_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_body()))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(SHELL_OVERFLOW_MENU_ITEM_H_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(0.0, SPACE_MD, 0.0, SPACE_MD))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Paint::Background(idle.get_bg())
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Paint::Background(hov.get_bg())
    }
    .get_paint();
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        draw_app_icon_glyph(glyph, bounds, dl, icon_fg);
    };
    let label_owned: String = label_text.to_string();
    let a11y_owned: String = a11y_label.to_string();
    let item_node: NodeId = view! {
        row {
            style: row_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click
            canvas {
                style: icon_style
                painter: paint_icon
            }
            text {
                style: text_style
                { label_owned }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(item_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
        },
        (),
    );
    item_node
}

/// Mounts a subtle horizontal hairline divider separating action groups inside the top-right header overflow popover.
///
/// # Arguments
///
/// - `ThemeTokens` - Live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted non-interactive divider handle.
#[must_use]
fn mount_header_overflow_divider(tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let div_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(1.0))
        Space::Margin(Edges::new(4.0, 0.0, 4.0, 0.0))
        Paint::Background(pal.get_border())
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    view! {
        view {
            style: div_style
        }
    }
}

/// Mounts a single interactive action row inside the top-right header overflow popover with optional active-state emphasis.
///
/// # Arguments
///
/// - `AppIconGlyph` - Crisp vector icon glyph rendered on the left.
/// - `&str` - Visible action label.
/// - `&str` - Accessibility label for deterministic lookup and screen readers.
/// - `bool` - Whether this option is currently active/selected.
/// - `ThemeTokens` - Live design tokens.
/// - `F` - Click callback invoked when the menu item is activated.
///
/// # Returns
///
/// - `NodeId` - Mounted menu item row handle.
#[must_use]
fn mount_header_overflow_toggle_item<F>(
    glyph: AppIconGlyph,
    label_text: &str,
    a11y_label: &str,
    is_active: bool,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let idle: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, false, false);
    let hov: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, true, false);
    let active_bg: Color =
        ThemeTokens::blend_over(pal.get_primary().with_alpha(26), pal.get_card());
    let row_bg: Color = if is_active { active_bg } else { idle.get_bg() };
    let icon_fg: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_muted_foreground()
    };
    let text_fg: Color = if is_active {
        pal.get_primary()
    } else {
        pal.get_foreground()
    };
    let icon_style: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let text_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_body()))
        Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Medium })
        Text::Color(text_fg)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(SHELL_OVERFLOW_MENU_ITEM_H_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(0.0, SPACE_MD, 0.0, SPACE_MD))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Paint::Background(row_bg)
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Paint::Background(if is_active { active_bg } else { hov.get_bg() })
    }
    .get_paint();
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        draw_app_icon_glyph(glyph, bounds, dl, icon_fg);
    };
    let label_owned: String = label_text.to_string();
    let a11y_owned: String = a11y_label.to_string();
    let item_node: NodeId = view! {
        row {
            style: row_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click
            canvas {
                style: icon_style
                painter: paint_icon
            }
            text {
                style: text_style
                { label_owned }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(item_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
        },
        (),
    );
    item_node
}

/// Mounts the compact top-right header overflow (`⋯`) popover housing secondary actions (`Export`, `Command Palette`, `Theme`, `Files` on Mobile, and Chat Run Details controls) with click-outside and `Escape` dismissal.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<bool>` - Reactive open/closed flag for the overflow popover.
/// - `WorkspaceViewportMode` - Active responsive breakpoint tier.
/// - `ThemeTokens` - Initial design tokens.
/// - `Signal<Size>` - Reactive viewport size signal.
/// - `Signal<SafeAreaInsets>` - Reactive safe-area inset signal.
///
/// # Returns
///
/// - `NodeId` - Mounted fixed-position popover portal handle.
#[must_use]
fn mount_header_overflow_popover(
    state: &AgentClientState,
    open_sig: Signal<bool>,
    vp_mode: WorkspaceViewportMode,
    tokens: ThemeTokens,
    vp_sig: Signal<Size>,
    safe_sig: Signal<SafeAreaInsets>,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let host_platform: PlatformKind = ctx.get_platform();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let init_vp: Size = vp_sig.get_untracked();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let (init_hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry_for_platform(
            init_vp,
            init_safe,
            vp_mode,
            false,
            host_platform,
        );
    let init_top: f32 = init_hdr_h + 1.0 + SPACE_SM;
    let init_right: f32 = init_safe.get_right().max(0.0) + SPACE_SM;
    let snaps_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let inspector_tab_sig: Signal<Option<ChatInspectorTab>> = state.get_chat_inspector_tab();
    let prog_sig: Signal<ProgressiveContextState> = state.get_progressive_state();
    let call_records_sig: Signal<Vec<AgentCallRecord>> = state.get_thread_call_records();
    let stream_calls_sig: Signal<Vec<AgentCallRecord>> = state.get_streaming_call_records();
    let streaming_sig: Signal<bool> = state.get_composer_streaming();
    let swarm_snap_sig: Signal<SwarmBoardSnapshot> = state.get_swarm_board_snapshot();
    let charter_sig: Signal<TaskCharter> = state.get_task_charter();
    let coord_metrics_sig: Signal<CoordinationMetrics> = state.get_coordination_metrics();
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let snapshots_sig: Signal<Vec<SessionSnapshotSummary>> = state.get_active_thread_snapshots();
    let overflow_ever_opened: Signal<bool> = Signal::new(open_sig.get_untracked());
    let st_menu: AgentClientState = state.clone();
    let build_items = move || -> Vec<NodeId> {
        if !overflow_ever_opened.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
        let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
        let active_tab: Option<ChatInspectorTab> = inspector_tab_sig.get();
        let _prog: ProgressiveContextState = prog_sig.get();
        let cur_loc: AppLocale = locale_sig.get();
        let cur_prefs: UserPreferences = prefs_sig.get();
        let is_live: bool = streaming_sig.get();
        let persisted_calls: usize = call_records_sig
            .with(|recs: &Vec<AgentCallRecord>| recs.len())
            .unwrap_or(0);
        let live_calls: usize = stream_calls_sig
            .with(|recs: &Vec<AgentCallRecord>| recs.len())
            .unwrap_or(0);
        let total_calls: usize = persisted_calls.max(live_calls);
        let worker_cnt: usize = swarm_snap_sig
            .with(|snap: &SwarmBoardSnapshot| snap.get_workers().len())
            .unwrap_or(0);
        let charter_snap: TaskCharter = charter_sig.get();
        let metrics_snap: CoordinationMetrics = coord_metrics_sig.get();
        let mut items: Vec<NodeId> = Vec::with_capacity(11);
        let explorer_on: bool = snaps.iter().any(|s: &PluginStatusSnapshot| {
            s.get_manifest().get_id() == PLUGIN_ID_BUILTIN_EXPLORER && s.get_enabled()
        });
        if vp_mode == WorkspaceViewportMode::Mobile && explorer_on {
            let st_files: AgentClientState = st_menu.clone();
            let item: NodeId = mount_header_overflow_item(
                AppIconGlyph::Files,
                t(cur_loc, I18N_KEY_SHELL_BTN_FILES),
                t(cur_loc, I18N_KEY_SHELL_BTN_FILES),
                live_tok,
                move |_: &Event| {
                    let _: bool = open_sig.set_if_changed(false);
                    st_files.toggle_overlay(OverlayLayer::MobileFilesDrawer);
                },
            );
            items.push(item);
        }
        let st_export: AgentClientState = st_menu.clone();
        let export_item: NodeId = mount_header_overflow_item(
            AppIconGlyph::Export,
            t(cur_loc, I18N_KEY_EXPORT_BTN),
            t(cur_loc, I18N_KEY_EXPORT_BTN),
            live_tok,
            move |_: &Event| {
                let _: bool = open_sig.set_if_changed(false);
                st_export.push_overlay(OverlayLayer::ExportModal);
            },
        );
        items.push(export_item);
        let palette_on: bool = snaps.iter().any(|s: &PluginStatusSnapshot| {
            s.get_manifest().get_id() == PLUGIN_ID_BUILTIN_COMMAND_PALETTE && s.get_enabled()
        });
        if palette_on {
            let st_pal: AgentClientState = st_menu.clone();
            let pal_item: NodeId = mount_header_overflow_item(
                AppIconGlyph::Palette,
                t(cur_loc, I18N_KEY_SHELL_BTN_PALETTE),
                t(cur_loc, I18N_KEY_SHELL_BTN_PALETTE),
                live_tok,
                move |_: &Event| {
                    let _: bool = open_sig.set_if_changed(false);
                    st_pal.toggle_overlay(OverlayLayer::CommandPalette);
                },
            );
            items.push(pal_item);
        }
        let is_dark: bool = live_tok.get_mode() == ThemeMode::Dark;
        let theme_glyph: AppIconGlyph = if is_dark {
            AppIconGlyph::Sun
        } else {
            AppIconGlyph::Moon
        };
        let theme_label: &str = if is_dark {
            t(cur_loc, I18N_KEY_SHELL_THEME_LIGHT_MODE)
        } else {
            t(cur_loc, I18N_KEY_SHELL_THEME_DARK_MODE)
        };
        let st_theme: AgentClientState = st_menu.clone();
        let theme_item: NodeId = mount_header_overflow_item(
            theme_glyph,
            theme_label,
            t(cur_loc, I18N_KEY_SHELL_BTN_THEME),
            live_tok,
            move |_: &Event| {
                let _: bool = open_sig.set_if_changed(false);
                st_theme.toggle_theme_mode();
            },
        );
        items.push(theme_item);
        items.push(mount_header_overflow_divider(live_tok));
        let skills: Vec<LoadedSkillSummary> = st_menu.loaded_skill_summaries();
        let active_skills: usize = skills
            .iter()
            .filter(|s: &&LoadedSkillSummary| s.get_active())
            .count();
        let skills_title: &str = t(cur_loc, I18N_KEY_SKILLS_TAB_SKILLS);
        let skills_label: String = if active_skills > 0 {
            format!("{skills_title} {active_skills}/{}", skills.len())
        } else {
            format!("{skills_title} {}", skills.len())
        };
        let st_sk: AgentClientState = st_menu.clone();
        items.push(mount_header_overflow_toggle_item(
            AppIconGlyph::Rules,
            &skills_label,
            t(cur_loc, I18N_KEY_CHAT_A11Y_INSPECTOR_SKILLS),
            active_tab == Some(ChatInspectorTab::Skills),
            live_tok,
            move |_: &Event| {
                let _: bool = open_sig.set_if_changed(false);
                st_sk.select_mobile_tab(MOBILE_TAB_CHAT);
                st_sk.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
            },
        ));
        let mcps: Vec<LoadedMcpSummary> = st_menu.loaded_mcp_summaries();
        let mcp_title: &str = t(cur_loc, I18N_KEY_SKILLS_TAB_MCP);
        let mcp_label: String = format!("{mcp_title} {}", mcps.len());
        let st_mc: AgentClientState = st_menu.clone();
        items.push(mount_header_overflow_toggle_item(
            AppIconGlyph::Plugins,
            &mcp_label,
            t(cur_loc, I18N_KEY_CHAT_A11Y_INSPECTOR_MCP),
            active_tab == Some(ChatInspectorTab::Mcp),
            live_tok,
            move |_: &Event| {
                let _: bool = open_sig.set_if_changed(false);
                st_mc.select_mobile_tab(MOBILE_TAB_CHAT);
                st_mc.toggle_chat_inspector_tab(ChatInspectorTab::Mcp);
            },
        ));
        let calls_title: &str = t(cur_loc, I18N_KEY_INSPECTOR_TITLE_CALLS);
        let calls_label: String = if total_calls == 0 {
            calls_title.to_string()
        } else {
            format!("{calls_title} {total_calls}")
        };
        let st_cl: AgentClientState = st_menu.clone();
        items.push(mount_header_overflow_toggle_item(
            AppIconGlyph::Terminal,
            &calls_label,
            t(cur_loc, I18N_KEY_CHAT_A11Y_INSPECTOR_CALLS),
            active_tab == Some(ChatInspectorTab::Calls),
            live_tok,
            move |_: &Event| {
                let _: bool = open_sig.set_if_changed(false);
                st_cl.select_mobile_tab(MOBILE_TAB_CHAT);
                st_cl.toggle_chat_inspector_tab(ChatInspectorTab::Calls);
            },
        ));
        let topo_prefix: &str = t(cur_loc, I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_CHIP);
        let topo_live: &str = t(cur_loc, I18N_KEY_CHAT_STREAMING_LIVE);
        let topo_label: String = if is_live || worker_cnt > 0 {
            format!("{topo_prefix} · {topo_live}")
        } else {
            topo_prefix.to_string()
        };
        let topo_a11y: &str = t(cur_loc, I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_A11Y);
        let st_tp: AgentClientState = st_menu.clone();
        items.push(mount_header_overflow_toggle_item(
            AppIconGlyph::Swarm,
            &topo_label,
            topo_a11y,
            active_tab == Some(ChatInspectorTab::Topology),
            live_tok,
            move |_: &Event| {
                let _: bool = open_sig.set_if_changed(false);
                st_tp.select_mobile_tab(MOBILE_TAB_CHAT);
                st_tp.toggle_chat_inspector_tab(ChatInspectorTab::Topology);
            },
        ));
        let (ms_done, ms_total): (usize, usize) = charter_snap.milestone_progress();
        let saved_tok: u64 = metrics_snap.total_tokens_saved();
        let charter_title: &str = t(cur_loc, I18N_KEY_CHAT_CHARTER_TITLE);
        let charter_label: String = if ms_total > 0 && saved_tok > 0 {
            format!(
                "{charter_title} {ms_done}/{ms_total} · -{}",
                AgentClientState::format_compact_tokens(saved_tok)
            )
        } else if ms_total > 0 {
            format!("{charter_title} {ms_done}/{ms_total}")
        } else if saved_tok > 0 {
            format!(
                "{charter_title} -{}",
                AgentClientState::format_compact_tokens(saved_tok)
            )
        } else {
            charter_title.to_string()
        };
        let st_ch: AgentClientState = st_menu.clone();
        items.push(mount_header_overflow_toggle_item(
            AppIconGlyph::Replay,
            &charter_label,
            t(cur_loc, I18N_KEY_CHAT_A11Y_INSPECTOR_CHARTER),
            active_tab == Some(ChatInspectorTab::Charter),
            live_tok,
            move |_: &Event| {
                let _: bool = open_sig.set_if_changed(false);
                st_ch.select_mobile_tab(MOBILE_TAB_CHAT);
                st_ch.toggle_chat_inspector_tab(ChatInspectorTab::Charter);
            },
        ));
        let snap_count: usize = snapshots_sig
            .with(|items: &Vec<SessionSnapshotSummary>| items.len())
            .unwrap_or(0);
        let snap_title: &str = t(cur_loc, I18N_KEY_CHAT_TAB_SNAPSHOTS);
        let snap_label: String = if snap_count > 0 {
            format!("{snap_title} {snap_count}")
        } else {
            snap_title.to_string()
        };
        let st_sn: AgentClientState = st_menu.clone();
        items.push(mount_header_overflow_toggle_item(
            AppIconGlyph::Replay,
            &snap_label,
            t(cur_loc, I18N_KEY_CHAT_A11Y_INSPECTOR_SNAPSHOTS),
            active_tab == Some(ChatInspectorTab::Snapshots),
            live_tok,
            move |_: &Event| {
                let _: bool = open_sig.set_if_changed(false);
                st_sn.select_mobile_tab(MOBILE_TAB_CHAT);
                st_sn.toggle_chat_inspector_tab(ChatInspectorTab::Snapshots);
            },
        ));
        let cur_out_level: ChatOutputLevel = cur_prefs.get_output_level();
        let out_a11y: &str = t(cur_loc, I18N_KEY_CHAT_OUTPUT_LEVEL_A11Y);
        let live_pal: ThemePalette = live_tok.get_palette();
        let live_geo: ThemeGeometry = live_tok.get_geometry();
        let tab_rail_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(2.0))
            Space::Padding(Edges::all(2.0))
            Paint::Background(live_pal.get_muted())
            Paint::Border(Border::new(live_geo.get_border_width(), live_pal.get_border()))
            Paint::Radius(Length::Number(live_geo.get_radius_md()))
        };
        let level_tabs: [(ChatOutputLevel, &str); 3] = [
            (
                ChatOutputLevel::AiOnly,
                t(cur_loc, I18N_KEY_SET_OUTPUT_AI_ONLY),
            ),
            (
                ChatOutputLevel::ToolCalls,
                t(cur_loc, I18N_KEY_SET_OUTPUT_TOOL_CALLS),
            ),
            (
                ChatOutputLevel::FullProcess,
                t(cur_loc, I18N_KEY_SET_OUTPUT_FULL_PROCESS),
            ),
        ];
        let mut tab_nodes: Vec<NodeId> = Vec::with_capacity(level_tabs.len());
        for (target_level, tab_label) in level_tabs {
            let is_selected: bool = cur_out_level == target_level;
            let st_tab: AgentClientState = st_menu.clone();
            let tab_btn_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Height::Size(Length::Number(28.0))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(4.0, 6.0))
                Paint::Background(if is_selected {
                    live_pal.get_card()
                    } else {
                        Color::rgba(0, 0, 0, 0)
                })
                Paint::Radius(Length::Number(live_geo.get_radius_sm()))
                Interact::Cursor(CursorIcon::Pointer)
                Layout::Overflow(Overflow::Hidden)
            };
            let tab_txt_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Weight(if is_selected {
                    FontWeight::SemiBold
                    } else {
                        FontWeight::Medium
                })
                Text::Color(if is_selected {
                    live_pal.get_foreground()
                    } else {
                        live_pal.get_muted_foreground()
                })
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let tab_a11y: A11yProps = A11yProps::new(A11yRole::Tab, tab_label.to_string());
            let on_pick_tab = move |_: &Event| {
                let mut next: UserPreferences = st_tab.get_user_preferences().get_untracked();
                if next.get_output_level() != target_level {
                    let _: &mut UserPreferences = next.set_output_level(target_level);
                    st_tab.update_preferences(next);
                }
            };
            let tab_node: NodeId = view! {
                row {
                    style: tab_btn_style
                    a11y: tab_a11y
                    on_click: on_pick_tab
                    text {
                        style: tab_txt_style
                        { tab_label }
                    }
                }
            };
            tab_nodes.push(tab_node);
        }
        let rail_a11y: A11yProps = A11yProps::new(A11yRole::TabList, out_a11y.to_string());
        let rail_node: NodeId = view! {
            row {
                style: tab_rail_style
                a11y: rail_a11y
                for tab_id in tab_nodes {
                    { tab_id }
                }
            }
        };
        items.push(rail_node);
        items
    };
    let init_vp_h: f32 = vp_sig.get_untracked().get_height();
    let init_safe_b: f32 = safe_sig.get_untracked().get_bottom().max(0.0);
    let init_menu_max_h: f32 = (init_vp_h - init_top - init_safe_b - 12.0).max(160.0);
    let items_list_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Space::Padding(Edges::new(SPACE_XS, DESKTOP_SCROLLBAR_GUTTER_PX, SPACE_XS, SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let card_style: Style = style! {
        Layout::Position(Position::Absolute)
        Space::Inset(Inset::new(Some(init_top), Some(init_right), None, None))
        Width::Size(Length::Number(SHELL_OVERFLOW_MENU_WIDTH_PX))
        Height::Max(Length::Number(init_menu_max_h))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_lg()))
        Layout::Overflow(Overflow::Scroll)
        Interact::StopScroll(Toggle::On)
    };
    let portal_style: Style = style! {
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Layout::ZIndex(ZIndex::Layer(SHELL_OVERFLOW_MENU_Z_INDEX))
        Layout::Display(Display::None)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
    };
    let mut card_node: NodeId = NodeId::default();
    let overflow_loc: AppLocale = state.active_locale_untracked();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            scroll {
                node_ref: card_node
                style: card_style
                role: A11yRole::Group
                a11y_label: t(overflow_loc, I18N_KEY_SHELL_A11Y_OVERFLOW_MENU).to_string()
                column {
                    style: items_list_style
                    bind_children: build_items
                }
            }
        }
    };
    ctx.on_pointer_down(backdrop, move |ev: &Event| {
        if ev.get_target() == backdrop {
            let _: bool = open_sig.set_if_changed(false);
        }
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(backdrop) {
                let _: &mut PaintStyle = node
                    .get_mut_style()
                    .get_mut_paint()
                    .set_cursor(CursorIcon::Default);
            }
        },
        (),
    );
    ctx.on_key(card_node, move |ev: &Event| {
        if matches!(
            ev.get_kind(),
            EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
        ) && open_sig.get_untracked()
        {
            let _: bool = open_sig.set_if_changed(false);
        }
    });
    let h_open: SceneHandle = ctx.get_scene().clone();
    let h_pos: SceneHandle = ctx.get_scene().clone();
    let h_theme: SceneHandle = ctx.get_scene().clone();
    let prev_pop_open: Cell<bool> = Cell::new(false);
    let st_pop_vis: AgentClientState = state.clone();
    let (pop_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let is_open: bool = open_sig.get();
            if is_open {
                let _: bool = overflow_ever_opened.set_if_changed(true);
            }
            let was_open: bool = prev_pop_open.replace(is_open);
            if is_open == was_open {
                return;
            }
            let reduced: bool = is_app_reduced_motion(&st_pop_vis);
            h_open.with_write(
                |tree: &mut SceneTree| {
                    animate_overflow_popover_visibility(
                        tree, backdrop, card_node, is_open, reduced,
                    );
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let live_vp: Size = vp_sig.get();
            let live_safe: SafeAreaInsets = safe_sig.get();
            let (hdr_h, _, _, _): (f32, Edges, f32, f32) =
                compute_workspace_header_geometry_for_platform(
                    live_vp,
                    live_safe,
                    vp_mode,
                    false,
                    host_platform,
                );
            let next_top: f32 = hdr_h + 1.0 + SPACE_SM;
            let next_right: f32 = live_safe.get_right().max(0.0) + SPACE_SM;
            let next_max_h: f32 =
                (live_vp.get_height() - next_top - live_safe.get_bottom().max(0.0) - 12.0)
                    .max(160.0);
            h_pos.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(card_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = layout
                            .set_top(Some(next_top))
                            .set_right(Some(next_right))
                            .set_max_height(Length::Number(next_max_h));
                        tree.mark_dirty(card_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            h_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(card_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_card()))
                            .set_border(Border::new(lg.get_border_width(), lp.get_border()))
                            .set_radius(CornerRadius::all(lg.get_radius_lg()));
                        tree.mark_dirty(card_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[card_node]);
            tree.attach_scope(backdrop, pop_scope);
        },
        (),
    );
    backdrop
}

/// Mounts the calm icon-first top workspace header aligned 1:1 with `euv-example`, with reactive safe-area insets and at most 3 right-side actions (`New Chat`, `Files` on Desktop/Tablet, and compact Overflow `⋯` menu).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `WorkspaceViewportMode` - Active responsive breakpoint tier.
/// - `Size` - Initial logical viewport size in dp.
/// - `SafeAreaInsets` - Initial hardware safe-area insets.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Pair `(header_bar_portal, overflow_menu_portal)` mounted as siblings so the overflow popover stacks above workspace chrome.
#[must_use]
pub(crate) fn mount_workspace_header(
    state: &AgentClientState,
    tokens: ThemeTokens,
    vp_mode: WorkspaceViewportMode,
    init_vp: Size,
    init_safe: SafeAreaInsets,
) -> (NodeId, NodeId) {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let action_btn_sz: f32 = shell_action_btn_size_px(vp_mode);
    let allow_topbar_hover_bg: bool =
        vp_mode != WorkspaceViewportMode::Desktop && state.active_device_platform().is_mobile();
    let active_vid_sig: Signal<String> = state.get_active_plugin_view_id();
    let snaps_title_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let active_thread_title_sig: Signal<String> = state.get_active_thread_title();
    let active_tid_crumb_sig: Signal<String> = state.get_active_thread_id();
    let threads_crumb_sig: Signal<Vec<AgentConversationThread>> = state.get_threads();
    let st_parent_nav: AgentClientState = state.clone();
    let hdr_loc: AppLocale = state.active_locale_untracked();
    let title_locale_sig: Signal<AppLocale> = state.get_active_locale();
    let build_context_title = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let active_vid: String = active_vid_sig.get();
        let cur_title_loc: AppLocale = title_locale_sig.get();
        let context_label: String = if active_vid == VIEW_ID_CORE_CHAT {
            let raw_title: String = active_thread_title_sig.get();
            I18nLabels::default_thread_title(cur_title_loc, &raw_title)
        } else {
            let snaps: Vec<PluginStatusSnapshot> = snaps_title_sig.get();
            let raw_title: String = snaps
                .iter()
                .find_map(|snap: &PluginStatusSnapshot| {
                    snap.get_manifest()
                        .get_views()
                        .iter()
                        .find(|v: &&PluginViewSpec| v.get_id().as_str() == active_vid.as_str())
                        .map(|v: &PluginViewSpec| v.get_title().clone())
                })
                .unwrap_or_else(|| active_vid.clone());
            localized_plugin_view_title(cur_title_loc, &active_vid, &raw_title)
        };
        let title_text: String = if context_label.is_empty() {
            APP_BRAND_NAME.to_string()
        } else {
            context_label
        };
        let title_style: Style = style! {
            Text::Size(Length::Number(14.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(lp.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Interact::PointerEvents(PointerEvents::None)
        };
        let node: NodeId = view! {
            text {
                style: title_style
                { title_text }
            }
        };
        vec![node]
    };
    let build_parent_thread_crumb = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let active_vid: String = active_vid_sig.get();
        if active_vid != VIEW_ID_CORE_CHAT {
            return Vec::new();
        }
        let cur_title_loc: AppLocale = title_locale_sig.get();
        let active_tid: String = active_tid_crumb_sig.get();
        let all_threads: Vec<AgentConversationThread> = threads_crumb_sig.get();
        let Some(cur_thread) = all_threads
            .iter()
            .find(|t: &&AgentConversationThread| t.get_id().as_str() == active_tid.as_str())
        else {
            return Vec::new();
        };
        let Some(parent_id_ref) = cur_thread.try_get_parent_thread_id().as_deref() else {
            return Vec::new();
        };
        let parent_id: String = parent_id_ref.to_string();
        let parent_title: String = all_threads
            .iter()
            .find(|t: &&AgentConversationThread| t.get_id().as_str() == parent_id.as_str())
            .map(|t: &AgentConversationThread| {
                I18nLabels::default_thread_title(cur_title_loc, t.get_title())
            })
            .unwrap_or_else(|| t(cur_title_loc, I18N_KEY_SHELL_BACK_TO_PARENT).to_string());
        let pill_idle: SurfaceColors =
            lp.interaction_colors(InteractionRole::GhostSurface, false, false, false);
        let pill_hov: SurfaceColors =
            lp.interaction_colors(InteractionRole::GhostSurface, false, true, false);
        let pill_bg: Color =
            ThemeTokens::blend_over(lp.get_muted().with_alpha(170), pill_idle.get_bg());
        let pill_style: Style = style! {
            Width::Size(Length::FitContent)
            Width::Max(Length::Number(140.0))
            Height::Size(Length::Number(24.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(4.0))
            Space::Padding(Edges::new(0.0, 8.0, 0.0, 6.0))
            Paint::Background(pill_bg)
            Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Layout::Overflow(Overflow::Hidden)
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::Auto)
            Interact::StopEvent(Toggle::On)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let pill_hover_paint: PaintStyle = style! {
            Paint::Background(pill_hov.get_bg())
            Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
            Paint::Radius(Length::Number(RADIUS_PILL))
        }
        .get_paint();
        let back_icon_style: Style = style! {
            Width::Size(Length::Number(11.0))
            Height::Size(Length::Number(11.0))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let paint_back_ic = move |bounds: Rect, dl: &mut DisplayList| {
            let col: Color = UiThemeState::live_tokens_untracked(tokens)
                .get_palette()
                .get_muted_foreground();
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            let dx: f32 = bounds.get_width() * 0.22;
            let dy: f32 = bounds.get_height() * 0.28;
            dl.push(DrawCommand::Line {
                from: Point::new(cx + dx, cy - dy),
                to: Point::new(cx - dx, cy),
                color: col,
                width: 1.5,
            });
            dl.push(DrawCommand::Line {
                from: Point::new(cx - dx, cy),
                to: Point::new(cx + dx, cy + dy),
                color: col,
                width: 1.5,
            });
        };
        let back_lbl_style: Style = style! {
            Text::Size(Length::Number(11.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(lp.get_muted_foreground())
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Interact::PointerEvents(PointerEvents::None)
        };
        let sep_style: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Color(lp.get_muted_foreground())
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let st_back: AgentClientState = st_parent_nav.clone();
        let pid_click: String = parent_id;
        let a11y_back: String = format!(
            "{}: {parent_title}",
            t(cur_title_loc, I18N_KEY_SHELL_A11Y_BACK_TO_PARENT)
        );
        let crumb_node: NodeId = view! {
            row {
                style: pill_style
                role: A11yRole::Button
                a11y_label: a11y_back
                on_click: move |_: &Event| {
                    st_back.select_thread(&pid_click);
                }
                canvas {
                    style: back_icon_style
                    painter: paint_back_ic
                }
                text {
                    style: back_lbl_style
                    { parent_title }
                }
            }
        };
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(crumb_node) {
                    let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
                    let _: &mut SceneNode = node.set_hover_style(Some(pill_hover_paint));
                }
            },
            (),
        );
        let sep_node: NodeId = view! {
            text {
                style: sep_style
                { "/" }
            }
        };
        vec![crumb_node, sep_node]
    };
    let parent_crumb_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(4.0))
        Flex::Shrink(FlexFactor::None)
    };
    let parent_crumb_slot: NodeId = view! {
        row {
            style: parent_crumb_slot_style
            bind_children: build_parent_thread_crumb
        }
    };
    let brand_badge_px: f32 = if vp_mode == WorkspaceViewportMode::Mobile {
        SHELL_BRAND_BADGE_COMPACT_PX
    } else {
        SHELL_BRAND_BADGE_SIZE_PX
    };
    let brand_target_h: f32 = if vp_mode == WorkspaceViewportMode::Mobile {
        SHELL_MOBILE_TOUCH_TARGET_PX
    } else {
        SHELL_BRAND_TARGET_H_PX
    };
    let brand_badge: NodeId = mount_brand_logo_badge(tokens, brand_badge_px);
    let title_host_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Interact::PointerEvents(PointerEvents::None)
    };
    let title_host: NodeId = view! {
        row {
            style: title_host_style
            bind_children: build_context_title
        }
    };
    let home_idle: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, false, false);
    let home_btn_style: Style = style! {
        Height::Size(Length::Number(brand_target_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(2.0, SPACE_SM, 2.0, 4.0))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Paint::Background(home_idle.get_bg())
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Interact::Cursor(CursorIcon::Pointer)
    }
    .disable_auto_interactive_tint(!allow_topbar_hover_bg);
    let home_hover_paint: Option<PaintStyle> = if allow_topbar_hover_bg {
        let home_hov: SurfaceColors =
            pal.interaction_colors(InteractionRole::GhostSurface, false, true, false);
        Some(
            style! {
                Paint::Radius(Length::Number(geo.get_radius_md()))
                Paint::Background(home_hov.get_bg())
            }
            .get_paint(),
        )
    } else {
        None
    };
    let st_home: AgentClientState = state.clone();
    let on_home_click = move |_: &Event| {
        navigate_home_to_chat(&st_home);
    };
    let brand_node: NodeId = view! {
        row {
            style: home_btn_style
            role: A11yRole::Button
            a11y_label: t(hdr_loc, I18N_KEY_SHELL_BTN_HOME_CHAT).to_string()
            on_click: on_home_click
            { brand_badge }
            { title_host }
        }
    };
    let home_hov_sig: Signal<bool> = Signal::new(false);
    let home_press_sig: Signal<bool> = Signal::new(false);
    let mut ctx_home: Context = Context::current();
    ctx_home.on_pointer_enter(brand_node, move |_: &Event| {
        let _: bool = home_hov_sig.set_if_changed(true);
    });
    ctx_home.on_pointer_leave(brand_node, move |_: &Event| {
        let _: bool = home_hov_sig.set_if_changed(false);
        let _: bool = home_press_sig.set_if_changed(false);
    });
    ctx_home.on_pointer_down(brand_node, move |_: &Event| {
        let _: bool = home_press_sig.set_if_changed(true);
    });
    ctx_home.on_pointer_up(brand_node, move |_: &Event| {
        let _: bool = home_press_sig.set_if_changed(false);
    });
    ctx_home.on_pointer_cancel(brand_node, move |_: &Event| {
        let _: bool = home_press_sig.set_if_changed(false);
    });
    let home_scene: SceneHandle = ctx_home.get_scene().clone();
    let (home_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let is_hov: bool = home_hov_sig.get();
            let is_press: bool = home_press_sig.get();
            let eff_hov: bool = allow_topbar_hover_bg && is_hov;
            let eff_press: bool = allow_topbar_hover_bg && is_press;
            let surf: SurfaceColors =
                lp.interaction_colors(InteractionRole::GhostSurface, false, eff_hov, eff_press);
            let next_hover: Option<PaintStyle> = if allow_topbar_hover_bg {
                let hov_surf: SurfaceColors =
                    lp.interaction_colors(InteractionRole::GhostSurface, false, true, false);
                Some(
                    style! {
                        Paint::Radius(Length::Number(lg.get_radius_md()))
                        Paint::Background(hov_surf.get_bg())
                    }
                    .get_paint(),
                )
            } else {
                None
            };
            home_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(brand_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(surf.get_bg()))
                            .set_radius(CornerRadius::all(lg.get_radius_md()))
                            .set_disable_auto_interactive_tint(!allow_topbar_hover_bg);
                        let _: &mut SceneNode = node.set_hover_style(next_hover);
                        tree.mark_dirty(brand_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx_home.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(brand_node) {
                let _: &mut SceneNode = node.set_hover_style(home_hover_paint);
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            tree.attach_scope(brand_node, home_scope);
        },
        (),
    );
    let st_left_toggle: AgentClientState = state.clone();
    let on_left_toggle = move |_: &Event| match vp_mode {
        WorkspaceViewportMode::Desktop => {
            let cur: bool = st_left_toggle.get_left_pane_open().get_untracked();
            let _: bool = st_left_toggle.get_left_pane_open().set_if_changed(!cur);
        }
        WorkspaceViewportMode::Tablet | WorkspaceViewportMode::Mobile => {
            st_left_toggle.toggle_overlay(OverlayLayer::TabletHistoryDrawer);
        }
    };
    let left_glyph: AppIconGlyph = if vp_mode == WorkspaceViewportMode::Desktop {
        AppIconGlyph::Sidebar
    } else {
        AppIconGlyph::Menu
    };
    let history_btn: NodeId = mount_topbar_icon_action_btn(
        left_glyph,
        t(hdr_loc, I18N_KEY_SHELL_BTN_HISTORY),
        action_btn_sz,
        tokens,
        allow_topbar_hover_bg,
        on_left_toggle,
    );
    let perm_sig: Signal<PermissionPolicy> = state.get_permission_policy();
    let build_yolo_indicator = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_loc: AppLocale = title_locale_sig.get();
        if !perm_sig.get().get_mode().is_yolo() {
            return Vec::new();
        }
        let badge: NodeId = view! {
            EuvBadge {
                label: t(cur_loc, I18N_KEY_APPROVAL_YOLO).to_string()
                tokens: live_tok
                tone: EuvTone::Warning
            }
        };
        vec![badge]
    };
    let slot_row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let yolo_slot: NodeId = view! {
        row {
            style: slot_row_style
            bind_children: build_yolo_indicator
        }
    };
    let overflow_open_sig: Signal<bool> = state.get_header_overflow_menu_open();
    let st_new_top: AgentClientState = state.clone();
    let on_new_top = move |_: &Event| {
        let _: bool = overflow_open_sig.set_if_changed(false);
        st_new_top.request_new_chat_from_plus_button();
        if !st_new_top.get_new_chat_target_picker_open().get_untracked() {
            navigate_home_to_chat(&st_new_top);
        }
    };
    let new_chat_btn: NodeId = mount_topbar_icon_action_btn(
        AppIconGlyph::Plus,
        t(hdr_loc, I18N_KEY_SHELL_BTN_NEW_CHAT),
        action_btn_sz,
        init_tok,
        allow_topbar_hover_bg,
        on_new_top,
    );
    let right_open_sig: Signal<bool> = state.get_right_pane_open();
    let snaps_hdr_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let st_hdr_plugins: AgentClientState = state.clone();
    let build_files_header_btn = move || -> Vec<NodeId> {
        if vp_mode == WorkspaceViewportMode::Mobile {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_loc: AppLocale = title_locale_sig.get();
        let snaps: Vec<PluginStatusSnapshot> = snaps_hdr_sig.get();
        let explorer_on: bool = snaps.iter().any(|s: &PluginStatusSnapshot| {
            s.get_manifest().get_id() == PLUGIN_ID_BUILTIN_EXPLORER && s.get_enabled()
        });
        if !explorer_on {
            return Vec::new();
        }
        let st_right_toggle: AgentClientState = st_hdr_plugins.clone();
        let on_right_toggle = move |_: &Event| {
            let _: bool = overflow_open_sig.set_if_changed(false);
            match vp_mode {
                WorkspaceViewportMode::Desktop => {
                    let cur: bool = right_open_sig.get_untracked();
                    let _: bool = right_open_sig.set_if_changed(!cur);
                }
                WorkspaceViewportMode::Tablet | WorkspaceViewportMode::Mobile => {
                    st_right_toggle.toggle_overlay(OverlayLayer::MobileFilesDrawer);
                }
            }
        };
        let files_btn: NodeId = mount_topbar_icon_action_btn(
            AppIconGlyph::Files,
            t(cur_loc, I18N_KEY_SHELL_BTN_FILES),
            action_btn_sz,
            live_tok,
            allow_topbar_hover_bg,
            on_right_toggle,
        );
        vec![files_btn]
    };
    let files_hdr_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let files_hdr_slot: NodeId = view! {
        row {
            style: files_hdr_slot_style
            bind_children: build_files_header_btn
        }
    };
    let on_overflow_toggle = move |_: &Event| {
        let cur: bool = overflow_open_sig.get_untracked();
        let _: bool = overflow_open_sig.set_if_changed(!cur);
    };
    let overflow_btn: NodeId = mount_overflow_action_btn(
        t(hdr_loc, I18N_KEY_SHELL_BTN_MORE_ACTIONS),
        action_btn_sz,
        init_tok,
        allow_topbar_hover_bg,
        on_overflow_toggle,
    );
    let left_group_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let right_group_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let vp_hdr_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let host_platform: PlatformKind = Context::current().get_platform();
    let (init_hdr_h, init_hdr_pad, init_div_l, init_div_r): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry_for_platform(
            init_vp,
            init_safe,
            vp_mode,
            false,
            host_platform,
        );
    let header_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(init_hdr_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(init_hdr_pad)
        Paint::Background(pal.get_card())
        Flex::Shrink(FlexFactor::None)
    }
    .disable_auto_interactive_tint(true);
    let route_stack_hdr_sig: Signal<Vec<RouteEntry>> = state.get_route_stack();
    let st_back_hdr: AgentClientState = state.clone();
    let build_back_chevron = move || -> Vec<NodeId> {
        let stack: Vec<RouteEntry> = route_stack_hdr_sig.get();
        let cur_loc: AppLocale = title_locale_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        if stack.is_empty() {
            return Vec::new();
        }
        let st_pop: AgentClientState = st_back_hdr.clone();
        let back_label: String = format!("‹ {}", t(cur_loc, I18N_KEY_SHELL_BTN_HOME_CHAT));
        let back_btn: NodeId = mount_back_chevron_action_btn(
            &back_label,
            action_btn_sz,
            live_tok,
            allow_topbar_hover_bg,
            move |_: &Event| {
                let _: bool = st_pop.pop_route();
            },
        );
        vec![back_btn]
    };
    let back_slot_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let back_btn_slot: NodeId = view! {
        row {
            style: back_slot_style
            bind_children: build_back_chevron
        }
    };
    let mut left_group: NodeId = NodeId::default();
    let header_row: NodeId = view! {
        row {
            style: header_style
            row {
                node_ref: left_group
                style: left_group_style
                { history_btn }
                { back_btn_slot }
                { parent_crumb_slot }
                { brand_node }
            }
            row {
                style: right_group_style
                { yolo_slot }
                { new_chat_btn }
                { files_hdr_slot }
                { overflow_btn }
            }
        }
    };
    let overflow_popover: NodeId = mount_header_overflow_popover(
        state,
        overflow_open_sig,
        vp_mode,
        init_tok,
        vp_hdr_sig,
        safe_sig,
    );
    let mut ctx_hdr: Context = Context::current();
    let handle_hdr_safe: SceneHandle = ctx_hdr.get_scene().clone();
    let handle_hdr_theme: SceneHandle = ctx_hdr.get_scene().clone();
    let handle_hdr_vis: SceneHandle = ctx_hdr.get_scene().clone();
    let is_mobile_platform: bool = state.active_device_platform().is_mobile();
    if !is_mobile_platform {
        let last_hdr_click_at: Rc<Cell<Option<MonotonicInstant>>> = Rc::new(Cell::new(None));
        ctx_hdr.on_click(header_row, move |ev: &Event| {
            let target: NodeId = ev.get_target();
            if target != header_row && target != left_group {
                last_hdr_click_at.set(None);
                return;
            }
            let now: MonotonicInstant = MonotonicInstant::now();
            if let Some(prev) = last_hdr_click_at.get()
                && prev.elapsed_ms() <= 380.0
            {
                last_hdr_click_at.set(None);
                Context::request_toggle_window_maximize();
            } else {
                last_hdr_click_at.set(Some(now));
            }
        });
    }
    let chrome_hidden_sig: Signal<bool> = state.get_chrome_hidden();
    let hdr_prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let hdr_view_sig: Signal<String> = state.get_active_plugin_view_id();
    let hdr_kb_sig: Signal<bool> = ctx_hdr.get_keyboard_visible();
    let init_hdr_hidden: bool = is_mobile_platform
        && chrome_hidden_sig.get_untracked()
        && hdr_prefs_sig
            .get_untracked()
            .get_auto_hide_chrome_on_scroll()
        && hdr_view_sig.get_untracked().as_str() == VIEW_ID_CORE_CHAT
        && !hdr_kb_sig.get_untracked();
    let bottom_divider: NodeId = view! {
        EuvDivider {
            tokens: init_tok
        }
    };
    let div_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::new(0.0, init_div_r, 0.0, init_div_l))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let div_wrap: NodeId = view! {
        column {
            style: div_wrap_style
            { bottom_divider }
        }
    };
    let wrap_style: Style = style! {
        Layout::Position(Position::Absolute)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), None, Some(0.0)))
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME))
        if init_hdr_hidden { Layout::Display(Display::None) } else { Layout::Display(Display::Flex) }
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
        Paint::Background(pal.get_card())
    };
    let header_wrap: NodeId = view! {
        portal {
            style: wrap_style
            { header_row }
            { div_wrap }
        }
    };
    let prev_hdr_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
    let prev_hdr_hidden: Cell<bool> = Cell::new(init_hdr_hidden);
    let prev_hdr_overlay: Cell<bool> = Cell::new(false);
    let hdr_overlay_sig: Signal<Vec<OverlayLayer>> = state.get_overlay_stack();
    let hdr_webview_sig: Signal<bool> = state.get_dynamic_webview_open();
    let hdr_picker_sig: Signal<bool> = state.get_new_chat_target_picker_open();
    let st_hdr_motion: AgentClientState = state.clone();
    let left_open_hdr_sig: Signal<bool> = state.get_left_pane_open();
    let handle_new_chat_vis: SceneHandle = ctx_hdr.get_scene().clone();
    let (hdr_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        if vp_mode == WorkspaceViewportMode::Desktop {
            let _: Effect = Effect::new(move || {
                let hide_dup: bool = left_open_hdr_sig.get();
                let next_disp: Display = if hide_dup {
                    Display::None
                } else {
                    Display::Flex
                };
                handle_new_chat_vis.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(new_chat_btn)
                            && node.style_ref().get_layout().get_display() != next_disp
                        {
                            let _: &mut LayoutStyle =
                                node.get_mut_style().get_mut_layout().set_display(next_disp);
                            tree.mark_dirty(new_chat_btn, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
        }
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            if prev_hdr_theme.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let next_home_hover: Option<PaintStyle> = if allow_topbar_hover_bg {
                Some(
                    style! {
                        Paint::Radius(Length::Number(lg.get_radius_md()))
                        Paint::Background(lp.get_accent())
                    }
                    .get_paint(),
                )
            } else {
                None
            };
            handle_hdr_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(header_wrap) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_card()));
                        tree.mark_dirty(header_wrap, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(header_row) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(lp.get_card()))
                            .set_disable_auto_interactive_tint(true);
                        tree.mark_dirty(header_row, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(brand_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_disable_auto_interactive_tint(!allow_topbar_hover_bg);
                        let _: &mut SceneNode = node.set_hover_style(next_home_hover);
                        tree.mark_dirty(brand_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let live_safe: SafeAreaInsets = safe_sig.get();
            let live_vp: Size = vp_hdr_sig.get();
            let (next_h, next_pad, next_div_l, next_div_r): (f32, Edges, f32, f32) =
                compute_workspace_header_geometry_for_platform(
                    live_vp,
                    live_safe,
                    vp_mode,
                    false,
                    host_platform,
                );
            let next_div_pad: Edges = Edges::new(0.0, next_div_r, 0.0, next_div_l);
            handle_hdr_safe.with_write(
                |tree: &mut SceneTree| {
                    let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                    if let Some(node) = tree.get_node_mut(header_row) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = layout
                            .set_height(Length::Number(next_h))
                            .set_padding(next_pad);
                        tree.mark_dirty(header_row, dirty_all);
                    }
                    if let Some(node) = tree.get_node_mut(div_wrap) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_padding(next_div_pad);
                        tree.mark_dirty(div_wrap, dirty_all);
                    }
                    tree.mark_dirty(header_wrap, dirty_all);
                },
                (),
            );
        });
        Effect::new(move || {
            let is_mobile_vp: bool = vp_mode == WorkspaceViewportMode::Mobile;
            let has_fullscreen: bool = EuvFullscreenContext::use_active().get();
            let has_overlay: bool = hdr_overlay_sig
                .get()
                .iter()
                .any(|layer: &OverlayLayer| is_mobile_vp || *layer != OverlayLayer::CodeViewer)
                || hdr_webview_sig.get()
                || hdr_picker_sig.get()
                || has_fullscreen;
            let scroll_hidden: bool = is_mobile_platform
                && chrome_hidden_sig.get()
                && hdr_prefs_sig.get().get_auto_hide_chrome_on_scroll()
                && hdr_view_sig.get().as_str() == VIEW_ID_CORE_CHAT
                && !hdr_kb_sig.get();
            let should_hide: bool = has_overlay || scroll_hidden;
            if should_hide {
                let _: bool = overflow_open_sig.set_if_changed(false);
            }
            let prev_overlay: bool = prev_hdr_overlay.replace(has_overlay);
            let prev_hidden: bool = prev_hdr_hidden.replace(should_hide);
            if prev_hidden == should_hide {
                return;
            }
            let overlay_edge: bool = has_overlay || prev_overlay;
            let snap_now: bool = overlay_edge || is_app_reduced_motion(&st_hdr_motion);
            handle_hdr_vis.with_write(
                |tree: &mut SceneTree| {
                    animate_chrome_bar_visibility(
                        tree,
                        header_wrap,
                        should_hide,
                        -MOTION_CHROME_TOP_FALLBACK_Y_PX,
                        snap_now,
                    );
                },
                (),
            );
        })
    });
    ctx_hdr.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[header_wrap, header_row, brand_node]);
            tree.attach_scope(header_wrap, hdr_scope);
        },
        (),
    );
    (header_wrap, overflow_popover)
}

/// Mounts one keep-alive center-stage plugin view wrapped in a full-height flex slot container.
///
/// # Arguments
///
/// - `&str` - Active plugin view identifier to mount.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active live design tokens.
/// - `bool` - Whether compact viewport layout is active.
/// - `f32` - Active logical viewport height in pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted keep-alive plugin slot column handle.
#[must_use]
fn mount_center_stage_plugin_slot(
    active_vid: &str,
    state: &AgentClientState,
    cur_tok: ThemeTokens,
    is_compact: bool,
    vp_height: f32,
) -> NodeId {
    let child: NodeId = view! {
        PluginView {
            view_id: active_vid
            state: state.clone()
            tokens: cur_tok
            is_compact: is_compact
            vp_height: vp_height
        }
    };
    let slot_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    view! {
        column {
            style: slot_style
            { child }
        }
    }
}

/// Mounts one keep-alive mobile workspace pane (history drawer, chat stage, or wrapped plugin view) with reactive header top-padding.
///
/// # Arguments
///
/// - `MobileWorkspacePane` - Target mobile pane variant.
/// - `&str` - Active plugin view identifier for chat/tools panes.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active live design tokens.
/// - `(WorkspaceViewportMode, f32, PlatformKind)` - Layout tuple `(vp_mode, vp_h, host_platform)`.
/// - `(Signal<Size>, Signal<SafeAreaInsets>, Signal<bool>)` - Reactive `(viewport, safe_area, keyboard_visible)` signals.
///
/// # Returns
///
/// - `NodeId` - Mounted keep-alive mobile pane root node handle.
#[must_use]
fn mount_mobile_workspace_pane_view(
    pane: MobileWorkspacePane,
    cur_vid: &str,
    state: &AgentClientState,
    cur_tok: ThemeTokens,
    layout: (WorkspaceViewportMode, f32, PlatformKind),
    signals: (Signal<Size>, Signal<SafeAreaInsets>, Signal<bool>),
) -> NodeId {
    let (vp_mode, vp_h, host_platform): (WorkspaceViewportMode, f32, PlatformKind) = layout;
    let (vp_sig, safe_area_sig, kb_vis_sig): (Signal<Size>, Signal<SafeAreaInsets>, Signal<bool>) =
        signals;
    let cur_vp: Size = vp_sig.get_untracked();
    let cur_safe: SafeAreaInsets = safe_area_sig.get_untracked();
    let (init_mob_hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry_for_platform(
            cur_vp,
            cur_safe,
            vp_mode,
            false,
            host_platform,
        );
    match pane {
        MobileWorkspacePane::History => {
            let hist_wrap_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Height::Min(Length::Number(0.0))
                Space::Padding(Edges::new(init_mob_hdr_h, 0.0, 0.0, 0.0))
                Flex::Direction(FlexDirection::Column)
                Layout::Overflow(Overflow::Hidden)
            };
            let inner: NodeId = view! {
                HistoryPane {
                    state: state.clone()
                    tokens: cur_tok
                }
            };
            let hist_wrap: NodeId = view! {
                column {
                    style: hist_wrap_style
                    { inner }
                }
            };
            attach_reactive_mobile_top_padding(hist_wrap, state, vp_sig, safe_area_sig, kb_vis_sig);
            hist_wrap
        }
        MobileWorkspacePane::Chat | MobileWorkspacePane::Tools => {
            let inner: NodeId = view! {
                PluginView {
                    view_id: cur_vid
                    state: state.clone()
                    tokens: cur_tok
                    is_compact: true
                    vp_height: vp_h
                }
            };
            if cur_vid == VIEW_ID_CORE_CHAT {
                inner
            } else {
                let non_chat_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Height::Min(Length::Number(0.0))
                    Space::Padding(Edges::new(init_mob_hdr_h, 0.0, 0.0, 0.0))
                    Flex::Direction(FlexDirection::Column)
                    Layout::Overflow(Overflow::Hidden)
                };
                let non_chat_wrap: NodeId = view! {
                    column {
                        style: non_chat_style
                        { inner }
                    }
                };
                attach_reactive_mobile_top_padding(
                    non_chat_wrap,
                    state,
                    vp_sig,
                    safe_area_sig,
                    kb_vis_sig,
                );
                non_chat_wrap
            }
        }
    }
}

/// Mounts the unified Center Stage combining Chat, Code Viewer/Editor, Terminal/YOLO, Swarm, and Progressive Rules inside one page.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `WorkspaceViewportMode` - Active responsive breakpoint tier.
/// - `f32` - Active viewport logical height in pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted center stage column handle.
#[must_use]
pub(crate) fn mount_center_stage(
    state: &AgentClientState,
    tokens: ThemeTokens,
    vp_mode: WorkspaceViewportMode,
    vp_height: f32,
) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let active_vid_sig: Signal<String> = state.get_active_plugin_view_id();
    let stage_locale_sig: Signal<AppLocale> = state.get_active_locale();
    let is_compact: bool = vp_mode == WorkspaceViewportMode::Mobile;
    let st_body: AgentClientState = state.clone();
    let ctx: Context = Context::current();
    let ctx_center: Context = ctx.clone();
    let stage_scene: SceneHandle = ctx.get_scene().clone();
    let body_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    let body_host: NodeId = view! {
        column {
            style: body_host_style
        }
    };
    let mounted_views: Rc<RefCell<HashMap<String, NodeId>>> = Rc::new(RefCell::new(HashMap::new()));
    let prev_vid: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let last_locale: Rc<Cell<AppLocale>> = Rc::new(Cell::new(stage_locale_sig.get_untracked()));
    let last_theme_key: Rc<Cell<ThemeKey>> = Rc::new(Cell::new(init_tok.key()));
    let body_scene: SceneHandle = stage_scene.clone();
    let (center_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let active_vid: String = active_vid_sig.get();
            let cur_loc: AppLocale = stage_locale_sig.get();
            let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
            let locale_changed: bool = last_locale.replace(cur_loc) != cur_loc;
            let theme_changed: bool = last_theme_key.replace(cur_tok.key()) != cur_tok.key();
            if locale_changed || theme_changed {
                let stale_ids: Vec<NodeId> = mounted_views
                    .try_borrow_mut()
                    .map(|mut map: RefMut<'_, HashMap<String, NodeId>>| {
                        if locale_changed {
                            let removed: Vec<NodeId> = map.values().copied().collect();
                            map.clear();
                            removed
                        } else {
                            let mut removed: Vec<NodeId> = Vec::new();
                            map.retain(|vid: &String, nid: &mut NodeId| {
                                if vid.as_str() == VIEW_ID_CORE_CHAT {
                                    true
                                } else {
                                    removed.push(*nid);
                                    false
                                }
                            });
                            removed
                        }
                    })
                    .unwrap_or_default();
                for old_nid in stale_ids.iter().copied() {
                    body_scene.remove_and_dispose_child(body_host, old_nid);
                }
            }
            let cached_nid: Option<NodeId> = mounted_views
                .try_borrow()
                .ok()
                .and_then(|map: Ref<'_, HashMap<String, NodeId>>| map.get(&active_vid).copied())
                .filter(|nid: &NodeId| {
                    body_scene.with_read(|tree: &SceneTree| tree.get_node(*nid).is_some(), false)
                });
            let mut mounted_new: bool = false;
            let active_wrapper: NodeId = if let Some(existing) = cached_nid {
                existing
            } else {
                mounted_new = true;
                let (view_scope, wrapper): (Scope, NodeId) = ReactiveRuntime::untracked(|| {
                    Scope::run(|_: Scope| {
                        Context::with(ctx_center.clone(), || {
                            mount_center_stage_plugin_slot(
                                active_vid.as_str(),
                                &st_body,
                                cur_tok,
                                is_compact,
                                vp_height,
                            )
                        })
                    })
                });
                body_scene.with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(wrapper, view_scope);
                        tree.append_child(body_host, wrapper);
                        let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(body_host, dirty_sub | DIRTY_PAINT);
                    },
                    (),
                );
                if active_vid.as_str() != VIEW_ID_CORE_CHAT {
                    let evicted_ids: Vec<NodeId> = mounted_views
                        .try_borrow_mut()
                        .map(|mut map: RefMut<'_, HashMap<String, NodeId>>| {
                            let mut removed: Vec<NodeId> = Vec::new();
                            map.retain(|vid: &String, nid: &mut NodeId| {
                                if vid.as_str() == VIEW_ID_CORE_CHAT
                                    || vid.as_str() == active_vid.as_str()
                                {
                                    true
                                } else {
                                    removed.push(*nid);
                                    false
                                }
                            });
                            removed
                        })
                        .unwrap_or_default();
                    for old_nid in evicted_ids.iter().copied() {
                        body_scene.remove_and_dispose_child(body_host, old_nid);
                    }
                }
                if let Ok(mut map) = mounted_views.try_borrow_mut() {
                    let _: Option<NodeId> = map.insert(active_vid.clone(), wrapper);
                }
                wrapper
            };
            let prev_opt: Option<String> = prev_vid
                .try_borrow_mut()
                .ok()
                .and_then(|mut slot: RefMut<'_, Option<String>>| slot.replace(active_vid.clone()));
            let view_switched: bool = prev_opt
                .as_deref()
                .is_some_and(|old_vid: &str| old_vid != active_vid.as_str());
            let all_slots: Vec<(String, NodeId)> = mounted_views
                .try_borrow()
                .map(|map: Ref<'_, HashMap<String, NodeId>>| {
                    map.iter()
                        .map(|(k, v): (&String, &NodeId)| (k.clone(), *v))
                        .collect()
                })
                .unwrap_or_default();
            let reduced: bool = is_app_reduced_motion(&st_body);
            let is_mobile_platform: bool = st_body.active_device_platform().is_mobile();
            let slide_dir: f32 = if prev_opt.as_deref() == Some(VIEW_ID_CORE_CHAT) {
                1.0
            } else if active_vid.as_str() == VIEW_ID_CORE_CHAT {
                -1.0
            } else {
                1.0
            };
            let vp_w: f32 = ctx_center.get_viewport_size().get_untracked().get_width();
            body_scene.with_write(
                |tree: &mut SceneTree| {
                    let mut display_changed: bool = mounted_new;
                    for (vid, nid) in all_slots.iter() {
                        if let Some(node) = tree.get_node_mut(*nid) {
                            let want: Display = if vid.as_str() == active_vid.as_str() {
                                Display::Flex
                            } else {
                                Display::None
                            };
                            if node.get_style().get_layout().get_display() != want {
                                let _: &mut LayoutStyle =
                                    node.get_mut_style().get_mut_layout().set_display(want);
                                let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(*nid, dirty_sub | DIRTY_PAINT);
                                display_changed = true;
                            }
                        }
                    }
                    if display_changed {
                        let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(body_host, dirty_sub | DIRTY_PAINT);
                    }
                    if view_switched {
                        if is_mobile_platform {
                            animate_mobile_page_slide_enter(
                                tree,
                                active_wrapper,
                                slide_dir,
                                vp_w,
                                reduced,
                            );
                        } else {
                            animate_center_view_enter(tree, active_wrapper, reduced);
                        }
                    }
                },
                (),
            );
        })
    });
    stage_scene.with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(body_host, center_scope);
        },
        (),
    );
    let export_notice_sig: Signal<String> = state.get_export_notice();
    let export_notice_target_sig: Signal<String> = state.get_export_notice_target();
    let st_export_notice: AgentClientState = state.clone();
    let build_export_notice = move || -> Vec<NodeId> {
        let notice_text: String = export_notice_sig.get();
        let target_uri: String = export_notice_target_sig.get();
        if notice_text.is_empty() {
            return Vec::new();
        }
        let has_target: bool = !target_uri.trim().is_empty();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(init_tok);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let icon_color: Color = lp.get_primary();
        let paint_check = move |bounds: Rect, dl: &mut DisplayList| {
            draw_exquisite_icon_by_key(ICON_KEY_CHECK, bounds, dl, icon_color);
        };
        let icon_style: Style = style! {
            Width::Size(Length::Number(SHELL_EXPORT_ICON_PX))
            Height::Size(Length::Number(SHELL_EXPORT_ICON_PX))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let txt_style: Style = style! {
            Text::Size(Length::Number(lg.get_font_body() - 1.5))
            Text::Color(lp.get_foreground())
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let st_dismiss: AgentClientState = st_export_notice.clone();
        let on_dismiss = move |_: &Event| {
            st_dismiss.dismiss_export_notice();
        };
        let dismiss_sz: f32 = if is_compact {
            SHELL_MOBILE_TOUCH_TARGET_PX
        } else {
            SHELL_ICON_BTN_SM_PX
        };
        let close_btn: NodeId = mount_icon_action_btn(
            AppIconGlyph::Close,
            t(
                st_export_notice.active_locale_untracked(),
                I18N_KEY_SHELL_BTN_DISMISS_EXPORT,
            ),
            dismiss_sz,
            live_tok,
            on_dismiss,
        );
        let body_cursor: CursorIcon = if has_target {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        };
        let body_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Interact::Cursor(body_cursor)
        };
        let st_jump: AgentClientState = st_export_notice.clone();
        let on_jump = move |_: &Event| {
            let _: bool = st_jump.activate_export_notice_target();
        };
        let bar_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::new(4.0, SPACE_MD, 4.0, SPACE_MD))
            Paint::Background(lp.get_card())
            Paint::Border(Border::new(SHELL_WORKSPACE_BORDER_PX, lp.get_border()))
            Flex::Shrink(FlexFactor::None)
        };
        let body_node: NodeId = if has_target {
            view! {
                row {
                    style: body_row_style
                    on_click: on_jump
                    canvas {
                        style: icon_style
                        painter: paint_check
                    }
                    text {
                        style: txt_style
                        { notice_text }
                    }
                }
            }
        } else {
            view! {
                row {
                    style: body_row_style
                    canvas {
                        style: icon_style
                        painter: paint_check
                    }
                    text {
                        style: txt_style
                        { notice_text }
                    }
                }
            }
        };
        let bar: NodeId = view! {
            row {
                style: bar_style
                { body_node }
                { close_btn }
            }
        };
        vec![bar]
    };
    let export_banner_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let export_banner_host: NodeId = view! {
        column {
            style: export_banner_host_style
            bind_children: build_export_notice
        }
    };
    let safe_stage_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let vp_stage_sig: Signal<Size> = ctx.get_viewport_size();
    let stage_chrome_sig: Signal<bool> = state.get_chrome_hidden();
    let stage_prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let stage_kb_sig: Signal<bool> = ctx.get_keyboard_visible();
    let stage_is_mobile_platform: bool = state.active_device_platform().is_mobile();
    let stage_host_platform: PlatformKind = ctx.get_platform();
    let init_stage_vid: String = active_vid_sig.get_untracked();
    let (init_stage_hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry_for_platform(
            vp_stage_sig.get_untracked(),
            safe_stage_sig.get_untracked(),
            vp_mode,
            false,
            stage_host_platform,
        );
    let init_stage_top_pad: f32 = if init_stage_vid.as_str() == VIEW_ID_CORE_CHAT {
        0.0
    } else {
        init_stage_hdr_h
    };
    let stage_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(Edges::new(init_stage_top_pad, 0.0, 0.0, 0.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
        Layout::Overflow(Overflow::Hidden)
    };
    let init_stage_loc: AppLocale = stage_locale_sig.get_untracked();
    let stage_node: NodeId = view! {
        column {
            style: stage_style
            role: A11yRole::Group
            a11y_label: t(init_stage_loc, I18N_KEY_SHELL_A11Y_MAIN_CONTENT).to_string()
            { export_banner_host }
            { body_host }
        }
    };
    let h_stage_pad: SceneHandle = ctx.get_scene().clone();
    let h_stage_loc: SceneHandle = ctx.get_scene().clone();
    let (stage_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let next_loc: AppLocale = stage_locale_sig.get();
            let next_lbl: String = t(next_loc, I18N_KEY_SHELL_A11Y_MAIN_CONTENT).to_string();
            h_stage_loc.with_write(
                |tree: &mut SceneTree| {
                    if let Some(a11y) = tree
                        .get_node_mut(stage_node)
                        .and_then(|node: &mut SceneNode| node.get_mut_a11y().as_mut())
                    {
                        let _: &mut A11yProps = a11y.set_label(next_lbl);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let vid_now: String = active_vid_sig.get();
            let vp_now: Size = vp_stage_sig.get();
            let safe_now: SafeAreaInsets = safe_stage_sig.get();
            let chrome_hidden_now: bool = stage_is_mobile_platform
                && stage_chrome_sig.get()
                && stage_prefs_sig.get().get_auto_hide_chrome_on_scroll()
                && vid_now.as_str() == VIEW_ID_CORE_CHAT
                && !stage_kb_sig.get();
            let (hdr_h_now, _, _, _): (f32, Edges, f32, f32) =
                compute_workspace_header_geometry_for_platform(
                    vp_now,
                    safe_now,
                    vp_mode,
                    chrome_hidden_now,
                    stage_host_platform,
                );
            let next_top: f32 = if vid_now.as_str() == VIEW_ID_CORE_CHAT {
                0.0
            } else {
                hdr_h_now
            };
            let next_pad: Edges = Edges::new(next_top, 0.0, 0.0, 0.0);
            h_stage_pad.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(stage_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(stage_node, dirty_sub | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(stage_node, stage_scope);
        },
        (),
    );
    stage_node
}

/// Mounts the responsive Export Conversation modal body with format selector (Markdown / JSON), live privacy redaction summary, scrollable redacted preview, Copy, Save to File, and Share actions.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Export modal body column handle.
#[must_use]
fn mount_export_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let loc: AppLocale = state.active_locale_untracked();
    let fmt_idx: Signal<usize> = Signal::new(0);
    let copied_sig: Signal<bool> = Signal::new(false);
    let format_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                t(loc, I18N_KEY_EXPORT_FORMAT_MD).to_string(),
                t(loc, I18N_KEY_EXPORT_FORMAT_JSON).to_string(),
            ]
            selected: fmt_idx
            tokens: init_tok
        }
    };
    let format_field: NodeId = view! {
        EuvField {
            label: t(loc, I18N_KEY_EXPORT_FORMAT_LABEL).to_string()
            error: String::new()
            control: format_seg
            tokens: init_tok
        }
    };
    let msgs_sig: Signal<Vec<ChatMessageData>> = state.get_chat_messages();
    let active_tid_sig: Signal<String> = state.get_active_thread_id();
    let export_open_sig: Signal<bool> = state.get_export_modal_open();
    let st_preview: AgentClientState = state.clone();
    let build_export_content = move || -> Vec<NodeId> {
        if !export_open_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let _msgs_len: usize = msgs_sig.with_ref(Vec::len);
        let _tid: String = active_tid_sig.get();
        let cur_loc: AppLocale = st_preview.active_locale_untracked();
        let format: ExportFormat = if fmt_idx.get() == 1 {
            ExportFormat::Json
        } else {
            ExportFormat::Markdown
        };
        let (summary_text, preview_text, full_content): (String, String, String) =
            match st_preview.build_sanitized_export_payload(format) {
                Ok(payload) => {
                    let raw: String = payload.as_str().to_string();
                    let stats_summary: String = payload.stats().summary_text();
                    (
                        t_replace(
                            cur_loc,
                            I18N_KEY_SHELL_STATUS_ZERO_SECRETS,
                            &[(I18N_PH_DETAIL, stats_summary.as_str())],
                        ),
                        raw.clone(),
                        raw,
                    )
                }
                Err(err_msg) => (err_msg.clone(), err_msg, String::new()),
            };
        let badge: NodeId = view! {
            EuvBadge {
                label: summary_text
                tone: EuvTone::Success
                tokens: live_tok
            }
        };
        let guarantee_title_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_foreground())
        };
        let guarantee_card_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::new(10.0, 12.0, 10.0, 12.0))
            Paint::Background(lp.get_background())
            Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
            Paint::Radius(Length::Number(lg.get_radius_md()))
            Flex::Shrink(FlexFactor::None)
        };
        let preview_lbl_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
            Flex::Shrink(FlexFactor::None)
        };
        let code_lang: EuvCodeLanguage = match format {
            ExportFormat::Markdown => EuvCodeLanguage::Markdown,
            ExportFormat::Json => EuvCodeLanguage::Json,
        };
        let export_filename: String = match format {
            ExportFormat::Markdown => SHELL_EXPORT_PREVIEW_MD_FILE.to_string(),
            ExportFormat::Json => SHELL_EXPORT_PREVIEW_JSON_FILE.to_string(),
        };
        let preview_heading: String = format!(
            "{} · {}",
            t(cur_loc, I18N_KEY_EXPORT_PREVIEW_LABEL),
            export_filename
        );
        let preview_code_block: NodeId = view! {
            EuvCodeBlock {
                code: preview_text
                tokens: live_tok
                language: code_lang
                filename: export_filename
                size_mode: EuvCodeBlockSizeMode::AutoExpandHeight
                text_select: TextSelectMode::SelectAndCopy
            }
        };
        let st_copy: AgentClientState = st_preview.clone();
        let copy_payload: String = full_content.clone();
        let build_copy_btn = move || -> Vec<NodeId> {
            let is_copied: bool = copied_sig.get();
            let copy_label: String = if is_copied {
                t(cur_loc, I18N_KEY_EXPORT_BTN_COPIED).to_string()
            } else {
                t(cur_loc, I18N_KEY_EXPORT_BTN_COPY).to_string()
            };
            let st_copy_click: AgentClientState = st_copy.clone();
            let payload_click: String = copy_payload.clone();
            let on_copy = move |_: &Event| {
                let _: bool = Context::current().copy_to_clipboard(&payload_click);
                let _: bool = copied_sig.set_if_changed(true);
                let msg: String = t(cur_loc, I18N_KEY_EXPORT_COPIED_NOTICE).to_string();
                st_copy_click.show_plain_notice(msg.clone());
                let _: bool = st_copy_click.get_status_banner().set_if_changed(msg);
            };
            let btn: NodeId = view! {
                EuvButton {
                    label: copy_label
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_copy
                }
            };
            vec![btn]
        };
        let copy_slot_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Shrink(FlexFactor::None)
        };
        let copy_btn: NodeId = view! {
            row {
                style: copy_slot_style
                bind_children: build_copy_btn
            }
        };
        let st_save: AgentClientState = st_preview.clone();
        let on_save = move |_: &Event| {
            let _: Result<(PathBuf, RedactionStats), String> =
                st_save.export_active_thread_with_notice(format);
            if !EuvOverlayStack::has_fullscreen() {
                st_save.close_overlay(OverlayLayer::ExportModal);
            }
        };
        let save_btn: NodeId = view! {
            EuvButton {
                label: t(cur_loc, I18N_KEY_EXPORT_BTN_SAVE).to_string()
                tokens: live_tok
                small()
                on_click: on_save
            }
        };
        let st_share: AgentClientState = st_preview.clone();
        let on_share = move |_: &Event| {
            let _: Result<bool, String> = st_share.share_active_thread_sanitized(format);
        };
        let share_btn: NodeId = view! {
            EuvButton {
                label: t(cur_loc, I18N_KEY_EXPORT_BTN_SHARE).to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_share
            }
        };
        let actions_row: NodeId = view! {
            EuvActionRow {
                { save_btn }
                { copy_btn }
                { share_btn }
            }
        };
        let body_col_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        };
        let col: NodeId = view! {
            column {
                style: body_col_style
                column {
                    style: guarantee_card_style
                    text {
                        style: guarantee_title_style
                        { t(cur_loc, I18N_KEY_EXPORT_REDACTION_GUARANTEE) }
                    }
                    { badge }
                }
                { actions_row }
                text {
                    style: preview_lbl_style
                    { preview_heading }
                }
                { preview_code_block }
            }
        };
        vec![col]
    };
    let content_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let fs_parking_style: Style = style! {
        Layout::Position(Position::Absolute)
        Width::Size(Length::Number(0.0))
        Height::Size(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::Auto)
    };
    let root_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let mut content_host: NodeId = NodeId::default();
    let mut fs_parking_host: NodeId = NodeId::default();
    let root_node: NodeId = view! {
        column {
            style: root_style
            { format_field }
            column {
                node_ref: content_host
                style: content_host_style
            }
            column {
                node_ref: fs_parking_host
                style: fs_parking_style
            }
        }
    };
    let ctx_export: Context = Context::current();
    let sc_export: SceneHandle = ctx_export.get_scene().clone();
    let sc_park_cleanup: SceneHandle = sc_export.clone();
    let fs_active_sig: Signal<bool> = EuvFullscreenContext::use_active();
    let (export_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            if !fs_active_sig.get() {
                sc_park_cleanup.replace_children_safe(fs_parking_host, &[]);
            }
        });
        Effect::new(move || {
            let next_children: Vec<NodeId> =
                Context::with(ctx_export.clone(), &build_export_content);
            park_fullscreen_subtrees_from_host(
                &sc_export,
                content_host,
                fs_parking_host,
                &next_children,
            );
            sc_export.replace_children_safe(content_host, &next_children);
        })
    });
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root_node, export_scope);
        },
        (),
    );
    root_node
}

/// Mounts the cross-platform Attach File sheet body offering a native OS picker trigger plus an interactive workspace file list fallback.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Attach File modal body column handle.
#[must_use]
fn mount_attach_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let loc: AppLocale = state.active_locale_untracked();
    let st_sys: AgentClientState = state.clone();
    let on_system_pick = move |_: &Event| {
        st_sys.close_overlay(OverlayLayer::AttachModal);
        st_sys.pick_attachment_file_native();
    };
    let sys_btn_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    let sys_btn: NodeId = view! {
        EuvButton {
            label: t(loc, I18N_KEY_ATTACH_BTN_SYSTEM).to_string()
            tokens: init_tok
            small()
            style: sys_btn_style
            on_click: on_system_pick
        }
    };
    let ws_tree_sig: Signal<FileTreeNode> = state.get_workspace_tree();
    let st_files: AgentClientState = state.clone();
    let build_file_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let _tree: FileTreeNode = ws_tree_sig.get();
        let cur_loc: AppLocale = st_files.active_locale_untracked();
        let entries: Vec<(String, PathBuf)> = st_files.list_workspace_attachable_files();
        if entries.is_empty() {
            let empty_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Space::Padding(Edges::all(SPACE_SM))
            };
            return vec![view! {
                text {
                    style: empty_style
                    { t(cur_loc, I18N_KEY_ATTACH_EMPTY_WORKSPACE) }
                }
            }];
        }
        let mut rows: Vec<NodeId> = Vec::with_capacity(entries.len());
        for (rel_display, full_path) in entries.into_iter() {
            let st_pick: AgentClientState = st_files.clone();
            let path_str: String = full_path.display().to_string();
            let on_pick = move |_: &Event| {
                let _: bool = st_pick.on_mobile_attachment_picked(&path_str);
            };
            let idle_surf: SurfaceColors =
                lp.interaction_colors(InteractionRole::NavItem, false, false, false);
            let hov_surf: SurfaceColors =
                lp.interaction_colors(InteractionRole::NavItem, false, true, false);
            let row_r: f32 = lg.get_radius_md();
            let row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(34.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
                Paint::Background(idle_surf.get_bg())
                Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                Paint::Radius(Length::Number(row_r))
                Interact::Cursor(CursorIcon::Pointer)
                Flex::Shrink(FlexFactor::None)
            };
            let icon_col: Color = lp.get_muted_foreground();
            let paint_file = move |bounds: Rect, dl: &mut DisplayList| {
                draw_exquisite_icon_by_key(ICON_KEY_FILES, bounds, dl, icon_col);
            };
            let icon_style: Style = style! {
                Width::Size(Length::Number(14.0))
                Height::Size(Length::Number(14.0))
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let lbl_style: Style = style! {
                Text::Size(Length::Number(12.5))
                Text::Color(lp.get_foreground())
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Interact::PointerEvents(PointerEvents::None)
            };
            let a11y_lbl: String = rel_display.clone();
            let row_node: NodeId = view! {
                row {
                    style: row_style
                    role: A11yRole::Button
                    a11y_label: a11y_lbl
                    on_click: on_pick
                    canvas {
                        style: icon_style
                        painter: paint_file
                    }
                    text {
                        style: lbl_style
                        { rel_display }
                    }
                }
            };
            let hov_paint: PaintStyle = style! {
                Paint::Background(hov_surf.get_bg())
                Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                Paint::Radius(Length::Number(row_r))
            }
            .get_paint();
            let ctx_r: Context = Context::current();
            ctx_r.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(row_node) {
                        let _: &mut SceneNode = node.set_hover_style(Some(hov_paint));
                    }
                },
                (),
            );
            rows.push(row_node);
        }
        rows
    };
    let heading_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(init_tok.get_palette().get_muted_foreground())
        Flex::Shrink(FlexFactor::None)
    };
    let list_scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Max(Length::Number(280.0))
        Height::Min(Length::Number(80.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(0.0, DESKTOP_SCROLLBAR_GUTTER_PX, 0.0, 0.0))
        Layout::Overflow(Overflow::Scroll)
        Interact::StopScroll(Toggle::On)
        Flex::Shrink(FlexFactor::None)
    };
    let root_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        column {
            style: root_style
            { sys_btn }
            text {
                style: heading_style
                { t(loc, I18N_KEY_ATTACH_WORKSPACE_FILES) }
            }
            scroll {
                style: list_scroll_style
                bind_children: build_file_rows
            }
        }
    }
}

/// Ensures the safe-area in-app floating double-back exit toast pill exists as a child of `host` and returns `(toast_portal_id, toast_text_id)`.
///
/// # Arguments
///
/// - `&Context` - Active UI context.
/// - `NodeId` - Root shell portal host node.
/// - `Signal<SafeAreaInsets>` - Reactive OS safe-area signal.
/// - `ThemeTokens` - Active design tokens.
/// - `&str` - Initial localized double-back exit prompt text.
/// - `&Cell<Option<(NodeId, NodeId)>>` - Cached lazy `(toast_portal, toast_text)` handles.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Mounted `(toast_portal, toast_text)` handles.
#[must_use]
fn ensure_double_back_exit_toast(
    ctx: &Context,
    host: NodeId,
    safe_area_sig: Signal<SafeAreaInsets>,
    tokens: ThemeTokens,
    prompt: &str,
    slot: &Cell<Option<(NodeId, NodeId)>>,
) -> (NodeId, NodeId) {
    if let Some(existing) = slot.get() {
        return existing;
    }
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let lp: ThemePalette = live_tok.get_palette();
    let safe_b: f32 = safe_area_sig.get_untracked().get_bottom().max(0.0);
    let portal_style: Style = style! {
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(None, Some(SPACE_MD), Some(safe_b + 36.0), Some(SPACE_MD)))
        Flex::Direction(FlexDirection::Row)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Interact::PointerEvents(PointerEvents::None)
        Layout::ZIndex(ZIndex::Layer(SHELL_EXIT_TOAST_Z_INDEX))
        Layout::Display(Display::None)
    };
    let pill_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Padding(Edges::new(8.0, 16.0, 8.0, 16.0))
        Paint::Background(lp.get_foreground())
        Paint::Border(Border::new(live_tok.get_geometry().get_border_width(), lp.get_border()))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::PointerEvents(PointerEvents::None)
    };
    let txt_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(lp.get_background())
        Interact::PointerEvents(PointerEvents::None)
    };
    let prompt_owned: String = prompt.to_string();
    let (portal, txt_node): (NodeId, NodeId) = ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            let portal_id: NodeId = tree.create_node(NodeKind::Portal, portal_style);
            let pill_id: NodeId = tree.create_node(NodeKind::View, pill_style);
            let txt_id: NodeId = tree.create_node(NodeKind::Text(prompt_owned), txt_style);
            tree.append_child(pill_id, txt_id);
            tree.append_child(portal_id, pill_id);
            tree.append_child(host, portal_id);
            (portal_id, txt_id)
        },
        (NodeId::default(), NodeId::default()),
    );
    slot.set(Some((portal, txt_node)));
    (portal, txt_node)
}

/// Executes the unified 3-Tier System Back + Double-Back-to-Exit state machine (aligned 1-to-1 with `euv/ui/src/router/impl.rs`).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&Context` - Active UI context providing `elapsed_ms()`, `request_exit()`, safe-area insets, and scene access.
/// - `NodeId` - Shell root node hosting the lazy exit toast pill.
/// - `ThemeTokens` - Fallback theme tokens.
/// - `&Cell<Option<u64>>` - Armed root double-back timestamp in milliseconds.
/// - `&Cell<bool>` - Whether the in-app exit toast pill is currently visible.
/// - `&Cell<Option<(NodeId, NodeId)>>` - Cached lazy `(toast_portal, toast_text)` handles.
fn dispatch_unified_system_back(
    state: &AgentClientState,
    ctx: &Context,
    host: NodeId,
    tokens: ThemeTokens,
    armed_exit_at_ms: &Cell<Option<u64>>,
    toast_visible: &Cell<bool>,
    exit_toast_slot: &Cell<Option<(NodeId, NodeId)>>,
) {
    let safe_area_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let scene: SceneHandle = ctx.get_scene().clone();
    let consumed: bool = state.handle_system_back_step();
    if consumed {
        armed_exit_at_ms.set(None);
        if toast_visible.replace(false)
            && let Some((tid, _)) = exit_toast_slot.get()
        {
            scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(tid) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(Display::None);
                    }
                    tree.cancel_subtree_transitions(tid);
                    tree.mark_dirty(tid, DIRTY_LAYOUT | DIRTY_PAINT);
                },
                (),
            );
        }
        return;
    }
    let now_ms: u64 = ctx.elapsed_ms();
    let second_press: bool = armed_exit_at_ms
        .get()
        .is_some_and(|prev: u64| now_ms.saturating_sub(prev) <= APP_DOUBLE_BACK_EXIT_WINDOW_MS);
    if second_press {
        armed_exit_at_ms.set(None);
        if toast_visible.replace(false)
            && let Some((tid, _)) = exit_toast_slot.get()
        {
            scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(tid) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(Display::None);
                    }
                    tree.cancel_subtree_transitions(tid);
                    tree.mark_dirty(tid, DIRTY_LAYOUT | DIRTY_PAINT);
                },
                (),
            );
        }
        ctx.request_exit();
        return;
    }
    armed_exit_at_ms.set(Some(now_ms));
    let loc: AppLocale = state.active_locale_untracked();
    let prompt_text: String = t(loc, I18N_KEY_SHELL_DOUBLE_BACK_EXIT).to_string();
    let handled_by_os: bool =
        SystemCapabilities::dispatch_native_action(NATIVE_ACTION_TOAST, &prompt_text, "");
    if !handled_by_os {
        let (tid, txt_id): (NodeId, NodeId) = ensure_double_back_exit_toast(
            ctx,
            host,
            safe_area_sig,
            tokens,
            &prompt_text,
            exit_toast_slot,
        );
        toast_visible.set(true);
        let safe_b: f32 = safe_area_sig.get_untracked().get_bottom().max(0.0);
        let reduced: bool = is_app_reduced_motion(state);
        scene.with_write(
            |tree: &mut SceneTree| {
                if let Some(tnode) = tree.get_node_mut(txt_id) {
                    let _: &mut SceneNode = tnode.set_kind(NodeKind::Text(prompt_text.clone()));
                    tree.mark_dirty(txt_id, DIRTY_TEXT);
                    tree.mark_dirty(txt_id, DIRTY_LAYOUT | DIRTY_PAINT);
                }
                if let Some(node) = tree.get_node_mut(tid) {
                    let st_mut: &mut Style = node.get_mut_style();
                    let _: &mut LayoutStyle = st_mut
                        .get_mut_layout()
                        .set_bottom(Some(safe_b + 36.0))
                        .set_display(Display::Flex);
                    let _: &mut PaintStyle = st_mut.get_mut_paint().set_opacity(1.0);
                }
                tree.cancel_subtree_transitions(tid);
                tree.mark_dirty(tid, DIRTY_LAYOUT | DIRTY_PAINT);
                if !reduced {
                    tree.start_transition({
                        let mut item_val: NodeTransition = NodeTransition::fade(
                            tid,
                            1.0,
                            0.0,
                            ThemeTokens::motion_duration(MOTION_STANDARD_SECS),
                            true,
                        );
                        let _: &mut NodeTransition = item_val
                            .set_delay(APP_DOUBLE_BACK_TOAST_HOLD_SECS)
                            .set_easing(MOTION_EASE_EXIT);
                        item_val
                    });
                }
            },
            (),
        );
    }
}

/// Attaches a zero-cost lazy portal slot that mounts `build_overlay` only when `open_sig` first becomes `true`.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<bool>` - Reactive open signal for the overlay.
/// - `BuildFn` - Factory constructing the overlay modal or drawer node on first activation.
///
/// # Returns
///
/// - `NodeId` - Hidden zero-size anchor slot holding the lazily mounted overlay.
#[must_use]
pub(crate) fn mount_lazy_overlay_slot<BuildFn>(
    state: &AgentClientState,
    open_sig: Signal<bool>,
    build_overlay: BuildFn,
) -> NodeId
where
    BuildFn: Fn(&AgentClientState, ThemeTokens) -> NodeId + 'static,
{
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let mounted_locale: Signal<Option<AppLocale>> = Signal::new(None);
    let st_clone: AgentClientState = state.clone();
    let build_slot = move || -> Vec<NodeId> {
        let Some(_) = mounted_locale.get() else {
            return Vec::new();
        };
        let live_tok: ThemeTokens =
            ReactiveRuntime::untracked(|| st_clone.get_theme().get_tokens().get());
        vec![build_overlay(&st_clone, live_tok)]
    };
    let slot_style: Style = style! {
        Layout::Position(Position::Absolute)
        Width::Size(Length::Number(0.0))
        Height::Size(Length::Number(0.0))
    };
    let slot: NodeId = view! {
        column {
            style: slot_style
            bind_children: build_slot
        }
    };
    let ctx: Context = Context::current();
    let (lazy_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let is_open: bool = open_sig.get();
            let cur_loc: AppLocale = locale_sig.get();
            if is_open && mounted_locale.get_untracked() != Some(cur_loc) {
                let _: bool = mounted_locale.set(Some(cur_loc));
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(slot, lazy_scope);
        },
        (),
    );
    slot
}

/// Opens the left or right drawer (or Desktop side pane) in response to a completed screen-edge swipe gesture.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `DrawerSide` - Edge side from which the user swiped inward.
/// - `f32` - Active viewport logical width in pixels.
fn open_drawer_from_edge_swipe(state: &AgentClientState, edge: DrawerSide, viewport_width: f32) {
    let vp_mode: WorkspaceViewportMode = AgentClientState::classify_viewport(viewport_width);
    match edge {
        DrawerSide::Left => {
            if state.get_active_plugin_view_id().get_untracked().as_str() != VIEW_ID_CORE_CHAT
                && state.can_go_back()
            {
                let _: bool = state.pop_route();
                return;
            }
            match vp_mode {
                WorkspaceViewportMode::Desktop => {
                    let _: bool = state.get_left_pane_open().set_if_changed(true);
                }
                WorkspaceViewportMode::Tablet | WorkspaceViewportMode::Mobile => {
                    state.push_overlay(OverlayLayer::TabletHistoryDrawer);
                }
            }
        }
        DrawerSide::Right => {
            if !state.is_plugin_enabled(PLUGIN_ID_BUILTIN_EXPLORER) {
                return;
            }
            match vp_mode {
                WorkspaceViewportMode::Desktop => {
                    let _: bool = state.get_right_pane_open().set_if_changed(true);
                }
                WorkspaceViewportMode::Tablet | WorkspaceViewportMode::Mobile => {
                    state.push_overlay(OverlayLayer::MobileFilesDrawer);
                }
            }
        }
    }
}

/// Attaches non-intrusive left/right screen-edge pointer swipe listeners onto `workspace_shell` to open the Left Sidebar and Right Code/Files drawers without hijacking vertical or code-block scrolling.
///
/// # Arguments
///
/// - `&mut Context` - Active reactive UI context.
/// - `NodeId` - Root workspace shell container node.
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<Size>` - Reactive viewport size signal.
fn attach_edge_swipe_open_gestures(
    ctx: &mut Context,
    workspace_shell: NodeId,
    state: &AgentClientState,
    vp_sig: Signal<Size>,
) {
    let armed_edge: Rc<Cell<Option<DrawerSide>>> = Rc::new(Cell::new(None));
    let mobile_armed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let start_x: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let start_y: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let kb_sig: Signal<bool> = ctx.get_keyboard_visible();
    let edge_down: Rc<Cell<Option<DrawerSide>>> = Rc::clone(&armed_edge);
    let mob_down: Rc<Cell<bool>> = Rc::clone(&mobile_armed);
    let sx_down: Rc<Cell<f32>> = Rc::clone(&start_x);
    let sy_down: Rc<Cell<f32>> = Rc::clone(&start_y);
    let st_down: AgentClientState = state.clone();
    ctx.on_pointer_down(workspace_shell, move |ev: &Event| {
        let next_ptr_nonce: u64 = st_down
            .get_workspace_pointer_down_nonce()
            .get_untracked()
            .wrapping_add(1);
        let _: bool = st_down
            .get_workspace_pointer_down_nonce()
            .set_if_changed(next_ptr_nonce);
        let vp_w_guard: f32 = vp_sig.get_untracked().get_width();
        let is_mobile_guard: bool =
            AgentClientState::classify_viewport(vp_w_guard) == WorkspaceViewportMode::Mobile;
        let has_blocking_ov: bool =
            EuvOverlayStack::has_fullscreen()
                || st_down.get_overlay_stack().get_untracked().iter().any(
                    |layer: &OverlayLayer| is_mobile_guard || *layer != OverlayLayer::CodeViewer,
                );
        if has_blocking_ov {
            edge_down.set(None);
            mob_down.set(false);
            return;
        }
        if let EventKind::PointerDown(pt) = ev.get_kind() {
            let vp_w: f32 = vp_sig.get_untracked().get_width();
            let is_mobile_vp: bool =
                AgentClientState::classify_viewport(vp_w) == WorkspaceViewportMode::Mobile;
            let edge: Option<DrawerSide> = classify_edge_swipe_start(pt.get_x(), vp_w);
            edge_down.set(edge);
            mob_down.set(is_mobile_vp);
            sx_down.set(pt.get_x());
            sy_down.set(pt.get_y());
        }
    });
    let edge_move: Rc<Cell<Option<DrawerSide>>> = Rc::clone(&armed_edge);
    let mob_move: Rc<Cell<bool>> = Rc::clone(&mobile_armed);
    let sx_move: Rc<Cell<f32>> = Rc::clone(&start_x);
    let sy_move: Rc<Cell<f32>> = Rc::clone(&start_y);
    let st_move: AgentClientState = state.clone();
    let scene_move: SceneHandle = ctx.get_scene().clone();
    ctx.on_pointer_move(workspace_shell, move |ev: &Event| {
        let edge_opt: Option<DrawerSide> = edge_move.get();
        let is_mob: bool = mob_move.get();
        if edge_opt.is_none() && !is_mob {
            return;
        }
        if let EventKind::PointerMove(pt) = ev.get_kind() {
            let dx: f32 = pt.get_x() - sx_move.get();
            let dy: f32 = pt.get_y() - sy_move.get();
            let vp: Size = vp_sig.get_untracked();
            if is_mob {
                if dx.abs() >= SHELL_SWIPE_TRIGGER_PX && dx.abs() > dy.abs() * SHELL_SWIPE_DIR_RATIO
                {
                    mob_move.set(false);
                    edge_move.set(None);
                    let side: DrawerSide = if dx > 0.0 {
                        DrawerSide::Left
                    } else {
                        DrawerSide::Right
                    };
                    open_drawer_from_edge_swipe(&st_move, side, vp.get_width());
                    return;
                }
                if dy >= 48.0 && dy > dx.abs() * 1.4 && kb_sig.get_untracked() {
                    mob_move.set(false);
                    edge_move.set(None);
                    scene_move.with_write(
                        |tree: &mut SceneTree| {
                            tree.update_focus(None);
                        },
                        (),
                    );
                    return;
                }
            }
            if let Some(edge) = edge_opt {
                if dy.abs() >= SHELL_SWIPE_VERTICAL_LOCK_PX && dy.abs() > dx.abs() {
                    edge_move.set(None);
                    return;
                }
                let expected_sign: f32 = match edge {
                    DrawerSide::Left => 1.0,
                    DrawerSide::Right => -1.0,
                };
                if is_horizontal_swipe_trigger(dx, dy, expected_sign) {
                    edge_move.set(None);
                    mob_move.set(false);
                    open_drawer_from_edge_swipe(&st_move, edge, vp.get_width());
                }
            }
        }
    });
    let edge_up: Rc<Cell<Option<DrawerSide>>> = Rc::clone(&armed_edge);
    let mob_up: Rc<Cell<bool>> = Rc::clone(&mobile_armed);
    let sx_up: Rc<Cell<f32>> = Rc::clone(&start_x);
    let sy_up: Rc<Cell<f32>> = Rc::clone(&start_y);
    let st_up: AgentClientState = state.clone();
    let scene_up: SceneHandle = ctx.get_scene().clone();
    ctx.on_pointer_up(workspace_shell, move |ev: &Event| {
        let edge_opt: Option<DrawerSide> = edge_up.replace(None);
        let is_mob: bool = mob_up.replace(false);
        if edge_opt.is_none() && !is_mob {
            return;
        }
        if let EventKind::PointerUp(pt) = ev.get_kind() {
            let dx: f32 = pt.get_x() - sx_up.get();
            let dy: f32 = pt.get_y() - sy_up.get();
            let vp: Size = vp_sig.get_untracked();
            if is_mob {
                if dx.abs() >= SHELL_SWIPE_TRIGGER_PX && dx.abs() > dy.abs() * SHELL_SWIPE_DIR_RATIO
                {
                    let side: DrawerSide = if dx > 0.0 {
                        DrawerSide::Left
                    } else {
                        DrawerSide::Right
                    };
                    open_drawer_from_edge_swipe(&st_up, side, vp.get_width());
                    return;
                }
                if dy >= 48.0 && dy > dx.abs() * 1.4 && kb_sig.get_untracked() {
                    scene_up.with_write(
                        |tree: &mut SceneTree| {
                            tree.update_focus(None);
                        },
                        (),
                    );
                    return;
                }
            }
            if let Some(edge) = edge_opt {
                let expected_sign: f32 = match edge {
                    DrawerSide::Left => 1.0,
                    DrawerSide::Right => -1.0,
                };
                if is_horizontal_swipe_trigger(dx, dy, expected_sign) {
                    open_drawer_from_edge_swipe(&st_up, edge, vp.get_width());
                }
            }
        }
    });
    let edge_cancel: Rc<Cell<Option<DrawerSide>>> = armed_edge;
    let mob_cancel: Rc<Cell<bool>> = mobile_armed;
    ctx.on_pointer_cancel(workspace_shell, move |_: &Event| {
        edge_cancel.set(None);
        mob_cancel.set(false);
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(workspace_shell) {
                let _: &mut PaintStyle = node
                    .get_mut_style()
                    .get_mut_paint()
                    .set_cursor(CursorIcon::Default);
            }
        },
        (),
    );
}

/// Mounts the shared horizontal body row hosting Desktop/Tablet panes with `Cmd+K` / `Ctrl+K` Command Palette support.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Edges` - Initial safe-area exclusion padding applied around the body row.
///
/// # Returns
///
/// - `NodeId` - Mounted flex row container handle.
#[must_use]
fn mount_pane_body_row(state: &AgentClientState, initial_padding: Edges) -> NodeId {
    let body_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Space::Padding(initial_padding)
        Flex::Direction(FlexDirection::Row)
    };
    let st_key: AgentClientState = state.clone();
    let on_key_palette = move |ui_event: &Event| {
        if let EventKind::KeyDown(KeyCode::Character('k' | 'K'), mods) = ui_event.get_kind()
            && (mods.get_meta() || mods.get_ctrl())
            && st_key.is_plugin_enabled(PLUGIN_ID_BUILTIN_COMMAND_PALETTE)
        {
            st_key.toggle_overlay(OverlayLayer::CommandPalette);
        }
    };
    let row_node: NodeId = view! {
        row {
            style: body_row_style
            on_key: on_key_palette
        }
    };
    let ctx_row: Context = Context::current();
    ctx_row.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(row_node) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(false);
            }
        },
        (),
    );
    row_node
}

/// Mutates a workspace pane node's `Display`, optional logical width, and top clearance padding in place without remounting its subtree.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active mutable scene tree.
/// - `NodeId` - Target pane or divider node handle.
/// - `bool` - Whether the node should be visible (`Display::Flex`) or collapsed (`Display::None`).
/// - `Option<f32>` - Optional logical width override in pixels (`None` keeps existing width).
/// - `Option<f32>` - Optional top clearance padding override in pixels (`None` keeps existing padding).
fn sync_pane_node_layout(
    tree: &mut SceneTree,
    node_id: NodeId,
    visible: bool,
    width_px: Option<f32>,
    top_pad_px: Option<f32>,
) {
    let desired_display: Display = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if let Some(node) = tree.get_node_mut(node_id) {
        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
        let mut changed: bool = false;
        if layout.get_display() != desired_display {
            let _: &mut LayoutStyle = layout.set_display(desired_display);
            changed = true;
        }
        if let Some(w_px) = width_px {
            let next_w: Length = Length::Number(w_px);
            if layout.get_width() != next_w {
                let _: &mut LayoutStyle = layout.set_width(next_w);
                changed = true;
            }
        }
        if let Some(top_px) = top_pad_px {
            let next_pad: Edges = Edges::new(top_px.max(0.0), 0.0, 0.0, 0.0);
            if layout.get_padding() != next_pad {
                let _: &mut LayoutStyle = layout.set_padding(next_pad);
                changed = true;
            }
        }
        if changed {
            let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            tree.mark_dirty(node_id, dirty_sub | DIRTY_PAINT);
        }
    }
}

/// Attaches a reactive top-padding scope onto a mobile workspace wrapper so its header offset stays synchronized across orientation changes, safe-area updates, and scroll-to-hide chrome transitions.
///
/// # Arguments
///
/// - `NodeId` - Mobile pane wrapper node receiving top header clearance padding.
/// - `&AgentClientState` - Shared reactive client state supplying scroll-hide chrome and active view signals.
/// - `Signal<Size>` - Reactive viewport size signal.
/// - `Signal<SafeAreaInsets>` - Reactive safe-area inset signal.
/// - `Signal<bool>` - Soft keyboard visibility signal.
fn attach_reactive_mobile_top_padding(
    target_node: NodeId,
    state: &AgentClientState,
    vp_sig: Signal<Size>,
    safe_sig: Signal<SafeAreaInsets>,
    kb_vis_sig: Signal<bool>,
) {
    let _: (&AgentClientState, Signal<bool>) = (state, kb_vis_sig);
    let ctx: Context = Context::current();
    let host_platform_mob: PlatformKind = ctx.get_platform();
    let handle: SceneHandle = ctx.get_scene().clone();
    let (pad_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let vp_now: Size = vp_sig.get();
            let safe_now: SafeAreaInsets = safe_sig.get();
            let (hdr_h_now, _, _, _): (f32, Edges, f32, f32) =
                compute_workspace_header_geometry_for_platform(
                    vp_now,
                    safe_now,
                    WorkspaceViewportMode::Mobile,
                    false,
                    host_platform_mob,
                );
            let next_pad: Edges = Edges::new(hdr_h_now.max(0.0), 0.0, 0.0, 0.0);
            handle.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(target_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(target_node, dirty_sub | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(target_node, pad_scope);
        },
        (),
    );
}

/// Mounts an interactive `euv-ui` [`EuvSplitPane`]-styled vertical resize gutter allowing users to drag-resize desktop workspace panels (`Sidebar`, `Chat`, `Right Explorer`, and `Code Viewer`) or double-click to reset.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
/// - `Signal<f32>` - Reactive target panel width signal updated live on drag.
/// - `(f32, f32, f32)` - Tuple `(min_px, max_px, default_px)` width constraints.
/// - `f32` - Direction sign (`+1.0` when dragging right widens target, `-1.0` when dragging left widens target).
/// - `&str` - Localized accessible label for the slider gutter.
/// - `PersistFn` - Callback invoked on drag release or double-click reset to persist the final width.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive split-pane resize gutter node.
#[must_use]
fn mount_workspace_split_gutter<PersistFn>(
    tokens: ThemeTokens,
    width_sig: Signal<f32>,
    bounds: (f32, f32, f32),
    direction_sign: f32,
    gutter_a11y: &str,
    on_commit: PersistFn,
) -> NodeId
where
    PersistFn: Fn(f32) + 'static,
{
    let (min_w, max_w, default_w): (f32, f32, f32) = bounds;
    let gutter_a11y_owned: String = gutter_a11y.to_string();
    let hovered: Signal<bool> = Signal::new(false);
    let dragging: Signal<bool> = Signal::new(false);
    let drag_start_x: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let drag_start_w: Rc<Cell<f32>> = Rc::new(Cell::new(default_w));
    let last_click_at: Rc<Cell<Option<MonotonicInstant>>> = Rc::new(Cell::new(None));
    let on_commit_rc: Rc<PersistFn> = Rc::new(on_commit);
    let gutter_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = live.get_palette();
        let (gutter_bg, _): (Color, Color) =
            EuvSplitPane::gutter_colors(pal, hovered.get(), dragging.get());
        let bg: Color = if hovered.get() || dragging.get() {
            gutter_bg
        } else {
            Color::rgba(0, 0, 0, 0)
        };
        style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Number(0.0))
            Flex::Grow(FlexFactor::One)
            Flex::Direction(FlexDirection::Column)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Paint::Background(bg)
            Interact::Cursor(CursorIcon::ColResize)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
        }
    };
    let line_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = live.get_palette();
        let (_, grip_col): (Color, Color) =
            EuvSplitPane::gutter_colors(pal, hovered.get(), dragging.get());
        let line_w: f32 = if dragging.get() {
            2.0
        } else if hovered.get() {
            1.5
        } else {
            1.0
        };
        style! {
            Width::Size(Length::Number(line_w))
            Height::Size(Length::Percent(100.0))
            Paint::Background(grip_col)
            Interact::PointerEvents(PointerEvents::None)
        }
    };
    let gutter_node: NodeId = view! {
        column {
            bind_style: gutter_style
            role: A11yRole::Slider
            a11y_label: gutter_a11y_owned
            view {
                bind_style: line_style
            }
        }
    };
    let mut ctx: Context = Context::current();
    let on_enter = move |_: &Event| {
        let _: bool = hovered.set_if_changed(true);
    };
    let on_leave = move |_: &Event| {
        let _: bool = hovered.set_if_changed(false);
    };
    let start_x_down: Rc<Cell<f32>> = Rc::clone(&drag_start_x);
    let start_w_down: Rc<Cell<f32>> = Rc::clone(&drag_start_w);
    let click_ts: Rc<Cell<Option<MonotonicInstant>>> = Rc::clone(&last_click_at);
    let commit_reset: Rc<PersistFn> = Rc::clone(&on_commit_rc);
    let on_down = move |ev: &Event| {
        if let EventKind::PointerDown(pt) = ev.get_kind() {
            let now: MonotonicInstant = MonotonicInstant::now();
            let prev_opt: Option<MonotonicInstant> = click_ts.replace(Some(now));
            if let Some(prev) = prev_opt
                && prev.elapsed_ms() <= 360.0
            {
                let reset_val: f32 = default_w.clamp(min_w, max_w);
                let _: bool = width_sig.set_if_changed(reset_val);
                commit_reset(reset_val);
                let _: bool = dragging.set_if_changed(false);
                return;
            }
            start_x_down.set(pt.get_x());
            start_w_down.set(width_sig.get_untracked().clamp(min_w, max_w));
            let _: bool = dragging.set_if_changed(true);
        }
    };
    ctx.on_pointer_enter(gutter_node, on_enter);
    ctx.on_pointer_leave(gutter_node, on_leave);
    ctx.on_pointer_down(gutter_node, on_down);
    let start_x_move: Rc<Cell<f32>> = Rc::clone(&drag_start_x);
    let start_w_move: Rc<Cell<f32>> = Rc::clone(&drag_start_w);
    let on_move = move |ev: &Event| {
        if dragging.get_untracked()
            && let EventKind::PointerMove(pt) = ev.get_kind()
        {
            let dx: f32 = (pt.get_x() - start_x_move.get()) * direction_sign;
            let next_w: f32 = (start_w_move.get() + dx).clamp(min_w, max_w);
            let _: bool = width_sig.set_if_changed(next_w);
        }
    };
    let commit_up: Rc<PersistFn> = Rc::clone(&on_commit_rc);
    let on_up = move |_: &Event| {
        if dragging.get_untracked() {
            let _: bool = dragging.set_if_changed(false);
            commit_up(width_sig.get_untracked().clamp(min_w, max_w));
        }
    };
    let on_cancel = move |_: &Event| {
        let _: bool = dragging.set_if_changed(false);
    };
    ctx.on_pointer_move(gutter_node, on_move);
    ctx.on_pointer_up(gutter_node, on_up);
    ctx.on_pointer_cancel(gutter_node, on_cancel);
    let slot_style: Style = style! {
        Width::Size(Length::Number(6.0))
        Height::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Flex::Shrink(FlexFactor::None)
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Stretch)
    };
    view! {
        column {
            style: slot_style
            { gutter_node }
        }
    }
}

/// Body of the `mount_docked_code_split` free function.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reference to a `AgentClientState`.
/// - `ThemeTokens` - A `ThemeTokens` parameter.
/// - `f32` - A 32-bit float (`f32`).
/// - `f32` - A 32-bit float (`f32`).
///
/// # Returns
///
/// - `(NodeId, NodeId)` - A `(NodeId, NodeId)` value.
#[must_use]
fn mount_docked_code_split(
    state: &AgentClientState,
    tokens: ThemeTokens,
    flex_grow: f32,
    top_pad: f32,
) -> (NodeId, NodeId) {
    let code_wrap_style: Style = style! {
        Flex::Grow(FlexFactor::Number(flex_grow))
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(Edges::new(top_pad.max(0.0), 0.0, 0.0, 0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    let editor: NodeId = view! {
        CodeEditorSurface {
            state: state.clone()
            tokens: tokens
            is_mobile: false
        }
    };
    let wrap: NodeId = view! {
        column {
            style: code_wrap_style
            { editor }
        }
    };
    let divider: NodeId = view! {
        { EuvDivider::vertical(tokens) }
    };
    (divider, wrap)
}

/// Mounts the complete single-page Codex-style responsive workspace root via declarative [`AgentWorkspaceRoot`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `NodeId` - Root scene node handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_agent_root(state: &AgentClientState) -> NodeId {
    view! {
        AgentWorkspaceRoot {
            state: state.clone()
        }
    }
}

/// Renders the complete single-page Codex-style responsive workspace root adapting across Desktop, Tablet, and Mobile viewports with canonical drawers, swipe gestures, and Android IME keyboard lift.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `NodeId` - Root scene node handle.
#[must_use]
pub(crate) fn render_agent_root(state: &AgentClientState) -> NodeId {
    let ctx: Context = Context::current();
    let init_sys_dark: bool = ctx.get_system_prefers_dark().get_untracked();
    let init_pref: ThemeModePreference = state.get_theme().get_mode_preference().get_untracked();
    state
        .get_theme()
        .set_mode_preference(init_pref, init_sys_dark);
    UiThemeState::provide(state.get_theme().clone());
    let runtime_store_sig: Signal<WorkspaceRuntimeStore> =
        state!(global WorkspaceRuntimeStore = WorkspaceRuntimeStore::default());
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let pal: ThemePalette = tokens.get_palette();
    let root_style: Style = style! {
        Width::Size(Length::Percent(SHELL_WORKSPACE_FULL_PERCENT))
        Height::Size(Length::Percent(SHELL_WORKSPACE_FULL_PERCENT))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
    };
    let root_node: NodeId = view! {
        column {
            style: root_style
        }
    };
    attach_live_theme_remap(state, root_node, tokens);
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let safe_area_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let kb_vis_sig: Signal<bool> = ctx.get_keyboard_visible();
    let kb_h_sig: Signal<f32> = ctx.get_keyboard_height();
    let reduced_motion_sig: Signal<bool> = state.get_reduced_motion();
    let mobile_nav_sig: Signal<String> = state.get_mobile_nav_key();
    let snaps_watch_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let prefs_watch_sig: Signal<UserPreferences> = state.get_user_preferences();
    let st_nav_watch: AgentClientState = state.clone();
    let st_back: AgentClientState = state.clone();
    let effective_layout_mode: fn(f32) -> WorkspaceViewportMode = |width: f32| {
        let requested: WorkspaceViewportMode = AgentClientState::classify_viewport(width);
        if requested == WorkspaceViewportMode::Desktop && width < SHELL_DESKTOP_DOCKED_MIN_PX {
            WorkspaceViewportMode::Tablet
        } else {
            requested
        }
    };
    let vp_mode_sig: Signal<WorkspaceViewportMode> =
        Signal::new(effective_layout_mode(vp_sig.get_untracked().get_width()));
    let explorer_enabled_sig: Signal<bool> =
        Signal::new(state.is_plugin_enabled(PLUGIN_ID_BUILTIN_EXPLORER));
    let sidebar_w_sig: Signal<f32> = Signal::new(
        state
            .get_user_preferences()
            .get_untracked()
            .get_sidebar_width_px(),
    );
    let right_explorer_w_sig: Signal<f32> = Signal::new(
        state
            .get_user_preferences()
            .get_untracked()
            .get_right_explorer_width_px(),
    );
    let code_viewer_w_sig: Signal<f32> = Signal::new(
        state
            .get_user_preferences()
            .get_untracked()
            .get_code_viewer_width_px(),
    );
    let st_shell: AgentClientState = state.clone();
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let left_open_sig: Signal<bool> = state.get_left_pane_open();
    let right_open_sig: Signal<bool> = state.get_right_pane_open();
    let code_open_sig: Signal<bool> = state.get_code_modal_open();
    let preview_sig: Signal<Option<FilePreviewPayload>> = state.get_file_preview();
    let mobile_pane_sig: Signal<MobileWorkspacePane> = state.get_mobile_pane();
    let build_responsive_workspace = move || -> Vec<NodeId> {
        let active_locale: AppLocale = locale_sig.get();
        let gutter_a11y_lbl: &str = t(active_locale, I18N_KEY_SHELL_A11Y_GUTTER_RESIZE);
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let vp_mode: WorkspaceViewportMode = vp_mode_sig.get();
        let vp: Size = vp_sig.get_untracked();
        let safe: SafeAreaInsets = safe_area_sig.get_untracked();
        let (header, header_overflow): (NodeId, NodeId) =
            mount_workspace_header(&st_shell, live_tok, vp_mode, vp, safe);
        let init_stage_pad: Edges = compute_workspace_stage_insets(vp, safe, false);
        match vp_mode {
            WorkspaceViewportMode::Desktop => {
                let init_explorer_on: bool = explorer_enabled_sig.get_untracked();
                let init_show_left: bool = left_open_sig.get_untracked();
                let init_has_preview: bool = preview_sig.get_untracked().is_some();
                let init_show_code: bool =
                    code_open_sig.get_untracked() && (init_explorer_on || init_has_preview);
                let init_allow_tree: bool =
                    !init_show_code || vp.get_width() >= SHELL_DESKTOP_HIDE_TREE_WHEN_CODE_BELOW_PX;
                let init_show_right: bool =
                    right_open_sig.get_untracked() && init_explorer_on && init_allow_tree;
                let body_row: NodeId = mount_pane_body_row(&st_shell, init_stage_pad);
                attach_stage_safe_insets(body_row, vp_sig, safe_area_sig);
                let init_left_w: f32 = if init_show_code {
                    SHELL_DESKTOP_SIDEBAR_MIN_PX
                } else {
                    sidebar_w_sig
                        .get_untracked()
                        .clamp(SHELL_DESKTOP_SIDEBAR_MIN_PX, SHELL_DESKTOP_SIDEBAR_MAX_PX)
                };
                let desk_host_platform: PlatformKind = Context::current().get_platform();
                let (init_desk_hdr_h, _, _, _): (f32, Edges, f32, f32) =
                    compute_workspace_header_geometry_for_platform(
                        vp,
                        safe,
                        vp_mode,
                        false,
                        desk_host_platform,
                    );
                let left_wrap_style: Style = style! {
                    if init_show_left { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
                    Width::Size(Length::Number(init_left_w))
                    Height::Size(Length::Percent(100.0))
                    Height::Min(Length::Number(0.0))
                    Space::Padding(Edges::new(init_desk_hdr_h, 0.0, 0.0, 0.0))
                    Flex::Direction(FlexDirection::Column)
                    Flex::Shrink(FlexFactor::None)
                    Layout::Overflow(Overflow::Hidden)
                };
                let left_inner: NodeId = view! {
                    HistoryPane {
                        state: st_shell.clone()
                        tokens: live_tok
                    }
                };
                let left_wrap: NodeId = view! {
                    column {
                        style: left_wrap_style
                        { left_inner }
                    }
                };
                let st_commit_left: AgentClientState = st_shell.clone();
                let left_div: NodeId = mount_workspace_split_gutter(
                    live_tok,
                    sidebar_w_sig,
                    (
                        MIN_SIDEBAR_WIDTH_PX,
                        MAX_SIDEBAR_WIDTH_PX,
                        DEFAULT_SIDEBAR_WIDTH_PX,
                    ),
                    1.0,
                    gutter_a11y_lbl,
                    move |w: f32| {
                        st_commit_left.set_workspace_panel_widths(Some(w), None, None);
                    },
                );
                let center_node: NodeId =
                    mount_center_stage(&st_shell, live_tok, vp_mode, vp.get_height());
                let init_tree_w: f32 = right_explorer_w_sig
                    .get_untracked()
                    .clamp(MIN_RIGHT_EXPLORER_WIDTH_PX, MAX_RIGHT_EXPLORER_WIDTH_PX);
                let right_wrap_style: Style = style! {
                    if init_show_right { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
                    Width::Size(Length::Number(init_tree_w))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::new(init_desk_hdr_h, 0.0, 0.0, 0.0))
                    Flex::Shrink(FlexFactor::None)
                };
                let right_inner: NodeId = view! {
                    CodeTreePane {
                        state: st_shell.clone()
                        tokens: live_tok
                    }
                };
                let right_wrap: NodeId = view! {
                    column {
                        style: right_wrap_style
                        { right_inner }
                    }
                };
                let st_commit_right: AgentClientState = st_shell.clone();
                let right_div: NodeId = mount_workspace_split_gutter(
                    live_tok,
                    right_explorer_w_sig,
                    (
                        MIN_RIGHT_EXPLORER_WIDTH_PX,
                        MAX_RIGHT_EXPLORER_WIDTH_PX,
                        DEFAULT_RIGHT_EXPLORER_WIDTH_PX,
                    ),
                    -1.0,
                    gutter_a11y_lbl,
                    move |w: f32| {
                        st_commit_right.set_workspace_panel_widths(None, Some(w), None);
                    },
                );
                let (_, code_wrap): (NodeId, NodeId) =
                    mount_docked_code_split(&st_shell, live_tok, 0.0, init_desk_hdr_h);
                let st_commit_code: AgentClientState = st_shell.clone();
                let code_div: NodeId = mount_workspace_split_gutter(
                    live_tok,
                    code_viewer_w_sig,
                    (
                        MIN_CODE_VIEWER_WIDTH_PX,
                        MAX_CODE_VIEWER_WIDTH_PX,
                        DEFAULT_CODE_VIEWER_WIDTH_PX,
                    ),
                    -1.0,
                    gutter_a11y_lbl,
                    move |w: f32| {
                        st_commit_code.set_workspace_panel_widths(None, None, Some(w));
                    },
                );
                let mut cur_ctx: Context = Context::current();
                let desk_scene: SceneHandle = cur_ctx.get_scene().clone();
                let init_code_w: f32 = code_viewer_w_sig
                    .get_untracked()
                    .clamp(MIN_CODE_VIEWER_WIDTH_PX, MAX_CODE_VIEWER_WIDTH_PX);
                cur_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let init_div_top: f32 = init_desk_hdr_h.max(safe.get_top());
                        sync_pane_node_layout(
                            tree,
                            left_div,
                            init_show_left,
                            None,
                            Some(init_div_top),
                        );
                        sync_pane_node_layout(
                            tree,
                            right_div,
                            init_show_right,
                            None,
                            Some(init_div_top),
                        );
                        sync_pane_node_layout(
                            tree,
                            code_div,
                            init_show_code,
                            None,
                            Some(init_div_top),
                        );
                        sync_pane_node_layout(
                            tree,
                            code_wrap,
                            init_show_code,
                            Some(init_code_w),
                            Some(init_desk_hdr_h),
                        );
                        tree.append_children(
                            body_row,
                            &[
                                left_wrap,
                                left_div,
                                center_node,
                                right_div,
                                right_wrap,
                                code_div,
                                code_wrap,
                            ],
                        );
                    },
                    (),
                );
                let (desk_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let exp_on: bool = explorer_enabled_sig.get();
                        let show_left: bool = left_open_sig.get();
                        let has_preview: bool = preview_sig.with_ref(Option::is_some);
                        let show_code: bool = code_open_sig.get() && (exp_on || has_preview);
                        let vp_now: Size = vp_sig.get();
                        let safe_now: SafeAreaInsets = safe_area_sig.get();
                        let allow_tree: bool = !show_code
                            || vp_now.get_width() >= SHELL_DESKTOP_HIDE_TREE_WHEN_CODE_BELOW_PX;
                        let show_right: bool = right_open_sig.get() && exp_on && allow_tree;
                        let left_w: f32 = sidebar_w_sig
                            .get()
                            .clamp(MIN_SIDEBAR_WIDTH_PX, MAX_SIDEBAR_WIDTH_PX);
                        let tree_w: f32 = right_explorer_w_sig
                            .get()
                            .clamp(MIN_RIGHT_EXPLORER_WIDTH_PX, MAX_RIGHT_EXPLORER_WIDTH_PX);
                        let max_code_budget: f32 = (vp_now.get_width()
                            - if show_left { left_w } else { 0.0 }
                            - if show_right { tree_w } else { 0.0 }
                            - 320.0)
                            .max(MIN_CODE_VIEWER_WIDTH_PX);
                        let code_w: f32 = code_viewer_w_sig
                            .get()
                            .clamp(MIN_CODE_VIEWER_WIDTH_PX, MAX_CODE_VIEWER_WIDTH_PX)
                            .min(max_code_budget);
                        let (hdr_h_now, _, _, _): (f32, Edges, f32, f32) =
                            compute_workspace_header_geometry_for_platform(
                                vp_now,
                                safe_now,
                                vp_mode,
                                false,
                                desk_host_platform,
                            );
                        desk_scene.with_write(
                            |tree: &mut SceneTree| {
                                sync_pane_node_layout(
                                    tree,
                                    left_wrap,
                                    show_left,
                                    Some(left_w),
                                    Some(hdr_h_now),
                                );
                                let div_top_now: f32 = hdr_h_now.max(safe_now.get_top());
                                sync_pane_node_layout(
                                    tree,
                                    left_div,
                                    show_left,
                                    None,
                                    Some(div_top_now),
                                );
                                sync_pane_node_layout(
                                    tree,
                                    right_div,
                                    show_right,
                                    None,
                                    Some(div_top_now),
                                );
                                sync_pane_node_layout(
                                    tree,
                                    right_wrap,
                                    show_right,
                                    Some(tree_w),
                                    Some(hdr_h_now),
                                );
                                sync_pane_node_layout(
                                    tree,
                                    code_div,
                                    show_code,
                                    None,
                                    Some(div_top_now),
                                );
                                sync_pane_node_layout(
                                    tree,
                                    code_wrap,
                                    show_code,
                                    Some(code_w),
                                    Some(hdr_h_now),
                                );
                            },
                            (),
                        );
                    })
                });
                cur_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(body_row, desk_scope);
                    },
                    (),
                );
                attach_edge_swipe_open_gestures(&mut cur_ctx, body_row, &st_shell, vp_sig);
                vec![body_row, header, header_overflow]
            }
            WorkspaceViewportMode::Tablet => {
                let init_has_preview: bool = preview_sig.get_untracked().is_some();
                let init_show_code: bool = code_open_sig.get_untracked()
                    && (explorer_enabled_sig.get_untracked() || init_has_preview);
                let body_row: NodeId = mount_pane_body_row(&st_shell, init_stage_pad);
                attach_stage_safe_insets(body_row, vp_sig, safe_area_sig);
                let center_node: NodeId =
                    mount_center_stage(&st_shell, live_tok, vp_mode, vp.get_height());
                let tab_host_platform: PlatformKind = Context::current().get_platform();
                let (init_tab_hdr_h, _, _, _): (f32, Edges, f32, f32) =
                    compute_workspace_header_geometry_for_platform(
                        vp,
                        safe,
                        vp_mode,
                        false,
                        tab_host_platform,
                    );
                let (code_div, code_wrap): (NodeId, NodeId) =
                    mount_docked_code_split(&st_shell, live_tok, 1.0, init_tab_hdr_h);
                let mut cur_ctx: Context = Context::current();
                let tab_scene: SceneHandle = cur_ctx.get_scene().clone();
                cur_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        sync_pane_node_layout(tree, code_div, init_show_code, None, None);
                        sync_pane_node_layout(
                            tree,
                            code_wrap,
                            init_show_code,
                            None,
                            Some(init_tab_hdr_h),
                        );
                        tree.append_children(body_row, &[center_node, code_div, code_wrap]);
                    },
                    (),
                );
                let (tab_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let has_preview: bool = preview_sig.with_ref(Option::is_some);
                        let show_code: bool =
                            code_open_sig.get() && (explorer_enabled_sig.get() || has_preview);
                        let vp_now: Size = vp_sig.get();
                        let safe_now: SafeAreaInsets = safe_area_sig.get();
                        let (hdr_h_now, _, _, _): (f32, Edges, f32, f32) =
                            compute_workspace_header_geometry_for_platform(
                                vp_now,
                                safe_now,
                                vp_mode,
                                false,
                                tab_host_platform,
                            );
                        tab_scene.with_write(
                            |tree: &mut SceneTree| {
                                sync_pane_node_layout(tree, code_div, show_code, None, None);
                                sync_pane_node_layout(
                                    tree,
                                    code_wrap,
                                    show_code,
                                    None,
                                    Some(hdr_h_now),
                                );
                            },
                            (),
                        );
                    })
                });
                cur_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(body_row, tab_scope);
                    },
                    (),
                );
                attach_edge_swipe_open_gestures(&mut cur_ctx, body_row, &st_shell, vp_sig);
                vec![body_row, header, header_overflow]
            }
            WorkspaceViewportMode::Mobile => {
                let vp_h: f32 = vp.get_height();
                let st_m: AgentClientState = st_shell.clone();
                let active_vid_m: Signal<String> = st_shell.get_active_plugin_view_id();
                let mob_loc_sig: Signal<AppLocale> = st_shell.get_active_locale();
                let mob_host_platform: PlatformKind = Context::current().get_platform();
                let ctx_mob: Context = Context::current();
                let mob_scene: SceneHandle = ctx_mob.get_scene().clone();
                let mobile_body_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Height::Min(Length::Number(0.0))
                    Space::Padding(init_stage_pad)
                    Flex::Direction(FlexDirection::Column)
                    Layout::Overflow(Overflow::Hidden)
                };
                let mobile_body: NodeId = view! {
                    column {
                        style: mobile_body_style
                    }
                };
                let mounted_mob_views: Rc<RefCell<HashMap<(MobileWorkspacePane, String), NodeId>>> =
                    Rc::new(RefCell::new(HashMap::new()));
                let prev_mob_key: Rc<RefCell<Option<(MobileWorkspacePane, String)>>> =
                    Rc::new(RefCell::new(None));
                let last_mob_loc: Rc<Cell<AppLocale>> =
                    Rc::new(Cell::new(mob_loc_sig.get_untracked()));
                let last_mob_theme: Rc<Cell<ThemeKey>> = Rc::new(Cell::new(live_tok.key()));
                let mob_scene_eff: SceneHandle = mob_scene.clone();
                let (mob_body_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let pane: MobileWorkspacePane = mobile_pane_sig.get();
                        let cur_loc: AppLocale = mob_loc_sig.get();
                        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(live_tok);
                        let loc_changed: bool = last_mob_loc.replace(cur_loc) != cur_loc;
                        let theme_changed: bool =
                            last_mob_theme.replace(cur_tok.key()) != cur_tok.key();
                        if loc_changed || theme_changed {
                            let stale_ids: Vec<NodeId> = mounted_mob_views
                                .try_borrow_mut()
                                .map(
                                    |mut map: RefMut<
                                        '_,
                                        HashMap<(MobileWorkspacePane, String), NodeId>,
                                    >| {
                                        if loc_changed {
                                            let removed: Vec<NodeId> =
                                                map.values().copied().collect();
                                            map.clear();
                                            removed
                                        } else {
                                            let mut removed: Vec<NodeId> = Vec::new();
                                            map.retain(
                                                |k: &(MobileWorkspacePane, String),
                                                 nid: &mut NodeId| {
                                                    if k.1.as_str() == VIEW_ID_CORE_CHAT {
                                                        true
                                                    } else {
                                                        removed.push(*nid);
                                                        false
                                                    }
                                                },
                                            );
                                            removed
                                        }
                                    },
                                )
                                .unwrap_or_default();
                            for old_nid in stale_ids.iter().copied() {
                                mob_scene_eff.remove_and_dispose_child(mobile_body, old_nid);
                            }
                        }
                        let cur_vid: String = match pane {
                            MobileWorkspacePane::History => String::new(),
                            MobileWorkspacePane::Chat | MobileWorkspacePane::Tools => {
                                active_vid_m.get()
                            }
                        };
                        let cur_key: (MobileWorkspacePane, String) = (pane, cur_vid.clone());
                        let cached_nid: Option<NodeId> = mounted_mob_views
                            .try_borrow()
                            .ok()
                            .and_then(
                                |map: Ref<'_, HashMap<(MobileWorkspacePane, String), NodeId>>| {
                                    map.get(&cur_key).copied()
                                },
                            )
                            .filter(|nid: &NodeId| {
                                mob_scene_eff.with_read(
                                    |tree: &SceneTree| tree.get_node(*nid).is_some(),
                                    false,
                                )
                            });
                        let mut mob_mounted_new: bool = false;
                        let active_child: NodeId = if let Some(existing) = cached_nid {
                            existing
                        } else {
                            mob_mounted_new = true;
                            let (mob_view_scope, mounted_child): (Scope, NodeId) =
                                ReactiveRuntime::untracked(|| {
                                    Scope::run(|_: Scope| {
                                        Context::with(ctx_mob.clone(), || {
                                            mount_mobile_workspace_pane_view(
                                                pane,
                                                cur_vid.as_str(),
                                                &st_m,
                                                cur_tok,
                                                (vp_mode, vp_h, mob_host_platform),
                                                (vp_sig, safe_area_sig, kb_vis_sig),
                                            )
                                        })
                                    })
                                });
                            mob_scene_eff.with_write(
                                |tree: &mut SceneTree| {
                                    tree.attach_scope(mounted_child, mob_view_scope);
                                    tree.append_child(mobile_body, mounted_child);
                                    let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                    tree.mark_dirty(mobile_body, dirty_sub | DIRTY_PAINT);
                                },
                                (),
                            );
                            if !(cur_key.0 == MobileWorkspacePane::Chat
                                && cur_key.1.as_str() == VIEW_ID_CORE_CHAT)
                            {
                                let evicted_ids: Vec<NodeId> = mounted_mob_views
                                    .try_borrow_mut()
                                    .map(
                                        |mut map: RefMut<
                                            '_,
                                            HashMap<(MobileWorkspacePane, String), NodeId>,
                                        >| {
                                            let mut removed: Vec<NodeId> = Vec::new();
                                            map.retain(
                                                |k: &(MobileWorkspacePane, String),
                                                 nid: &mut NodeId| {
                                                    let keep_chat: bool = k.0
                                                        == MobileWorkspacePane::Chat
                                                        && k.1.as_str() == VIEW_ID_CORE_CHAT;
                                                    if keep_chat || *k == cur_key {
                                                        true
                                                    } else {
                                                        removed.push(*nid);
                                                        false
                                                    }
                                                },
                                            );
                                            removed
                                        },
                                    )
                                    .unwrap_or_default();
                                for old_nid in evicted_ids.iter().copied() {
                                    mob_scene_eff.remove_and_dispose_child(mobile_body, old_nid);
                                }
                            }
                            if let Ok(mut map) = mounted_mob_views.try_borrow_mut() {
                                let _: Option<NodeId> = map.insert(cur_key.clone(), mounted_child);
                            }
                            mounted_child
                        };
                        let prev_opt: Option<(MobileWorkspacePane, String)> =
                            prev_mob_key.try_borrow_mut().ok().and_then(
                                |mut slot: RefMut<'_, Option<(MobileWorkspacePane, String)>>| {
                                    slot.replace(cur_key.clone())
                                },
                            );
                        let all_mob_slots: Vec<((MobileWorkspacePane, String), NodeId)> =
                            mounted_mob_views
                                .try_borrow()
                                .map(
                                    |map: Ref<
                                        '_,
                                        HashMap<(MobileWorkspacePane, String), NodeId>,
                                    >| {
                                        map.iter()
                                            .map(
                                                |(k, v): (
                                                    &(MobileWorkspacePane, String),
                                                    &NodeId,
                                                )| {
                                                    (k.clone(), *v)
                                                },
                                            )
                                            .collect()
                                    },
                                )
                                .unwrap_or_default();
                        let switched_prev: Option<(MobileWorkspacePane, String)> =
                            prev_opt.filter(|p: &(MobileWorkspacePane, String)| p != &cur_key);
                        let reduced: bool = is_app_reduced_motion(&st_m);
                        let is_mobile_platform: bool = st_m.active_device_platform().is_mobile();
                        let vp_w: f32 = vp_sig.get_untracked().get_width();
                        mob_scene_eff.with_write(
                            |tree: &mut SceneTree| {
                                let mut mob_disp_changed: bool = mob_mounted_new;
                                for (k, nid) in all_mob_slots.iter() {
                                    if let Some(node) = tree.get_node_mut(*nid) {
                                        let want: Display = if k == &cur_key {
                                            Display::Flex
                                        } else {
                                            Display::None
                                        };
                                        if node.get_style().get_layout().get_display() != want {
                                            let _: &mut LayoutStyle = node
                                                .get_mut_style()
                                                .get_mut_layout()
                                                .set_display(want);
                                            let dirty_sub: u16 =
                                                DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                            tree.mark_dirty(*nid, dirty_sub | DIRTY_PAINT);
                                            mob_disp_changed = true;
                                        }
                                    }
                                }
                                if mob_disp_changed {
                                    let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                    tree.mark_dirty(mobile_body, dirty_sub | DIRTY_PAINT);
                                }
                                if let Some(prev_key) = switched_prev {
                                    let rank: fn(&(MobileWorkspacePane, String)) -> u8 =
                                        |(p, v): &(MobileWorkspacePane, String)| -> u8 {
                                            match p {
                                                MobileWorkspacePane::History => 0,
                                                MobileWorkspacePane::Chat
                                                    if v.as_str() == VIEW_ID_CORE_CHAT =>
                                                {
                                                    1
                                                }
                                                _ => 2,
                                            }
                                        };
                                    let slide_dir: f32 = if rank(&cur_key) < rank(&prev_key) {
                                        -1.0
                                    } else {
                                        1.0
                                    };
                                    if is_mobile_platform {
                                        animate_mobile_page_slide_enter(
                                            tree,
                                            active_child,
                                            slide_dir,
                                            vp_w,
                                            reduced,
                                        );
                                    } else {
                                        animate_center_view_enter(tree, active_child, reduced);
                                    }
                                }
                            },
                            (),
                        );
                    })
                });
                mob_scene.with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(mobile_body, mob_body_scope);
                    },
                    (),
                );
                attach_stage_safe_insets(mobile_body, vp_sig, safe_area_sig);
                let mut cur_ctx: Context = Context::current();
                attach_edge_swipe_open_gestures(&mut cur_ctx, mobile_body, &st_shell, vp_sig);
                vec![mobile_body, header, header_overflow]
            }
        }
    };
    let init_kb_bottom: f32 = compute_workspace_keyboard_bottom_padding(
        kb_vis_sig.get_untracked(),
        kb_h_sig.get_untracked(),
        safe_area_sig.get_untracked().get_bottom(),
    );
    let workspace_col_style: Style = style! {
        Layout::Position(Position::Relative)
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(Edges::new(0.0, 0.0, init_kb_bottom, 0.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
    };
    let build_ws_rc: Rc<dyn Fn() -> Vec<NodeId>> = Rc::new(build_responsive_workspace);
    let build_ws_eb: Rc<dyn Fn() -> Vec<NodeId>> = Rc::clone(&build_ws_rc);
    let workspace_eb_style: Style = style! {
        Layout::Position(Position::Relative)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Height::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Direction(FlexDirection::Column)
    };
    let mut workspace_boundary: EuvErrorBoundary =
        EuvErrorBoundary::new(EB_NAME_WORKSPACE_SHELL.to_string(), tokens)
            .content(move || {
                let build_cb: Rc<dyn Fn() -> Vec<NodeId>> = Rc::clone(&build_ws_eb);
                let inner_style: Style = style! {
                    Layout::Position(Position::Relative)
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Height::Size(Length::Percent(100.0))
                    Height::Min(Length::Number(0.0))
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Flex::Direction(FlexDirection::Column)
                };
                view! {
                    column {
                        style: inner_style
                        bind_children: move || -> Vec<NodeId> { (build_cb)() }
                    }
                }
            })
            .fallback(
                move |record: &FaultRecord,
                      telemetry: ErrorBoundaryTelemetry,
                      retry: ErrorBoundaryRetryHandle|
                      -> NodeId {
                    let safe_now: SafeAreaInsets =
                        Context::current().get_safe_area().get_untracked();
                    let top_clearance: f32 =
                        compute_workspace_error_boundary_top_clearance(safe_now);
                    mount_safe_error_boundary_fallback(
                        record,
                        telemetry,
                        retry,
                        tokens,
                        top_clearance,
                    )
                },
            );
    let _: &mut EuvErrorBoundary = workspace_boundary.set_style(Some(workspace_eb_style));
    let workspace_boundary_node: NodeId = workspace_boundary.mount();
    let workspace_shell: NodeId = view! {
        column {
            style: workspace_col_style
            { workspace_boundary_node }
        }
    };
    let handle_kb: SceneHandle = ctx.get_scene().clone();
    let sys_back_sig: Signal<u64> = ctx.get_system_back();
    let last_back_seq: Rc<Cell<u64>> = Rc::new(Cell::new(sys_back_sig.get_untracked()));
    let armed_exit_at_ms: Rc<Cell<Option<u64>>> = Rc::new(Cell::new(None));
    let exit_toast_visible: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let exit_toast_slot: Rc<Cell<Option<(NodeId, NodeId)>>> = Rc::new(Cell::new(None));
    let armed_exit_ov: Rc<Cell<Option<u64>>> = Rc::clone(&armed_exit_at_ms);
    let toast_vis_ov: Rc<Cell<bool>> = Rc::clone(&exit_toast_visible);
    let toast_slot_ov: Rc<Cell<Option<(NodeId, NodeId)>>> = Rc::clone(&exit_toast_slot);
    let ov_stack_exit_sig: Signal<Vec<OverlayLayer>> = state.get_overlay_stack();
    let scene_ov_exit: SceneHandle = ctx.get_scene().clone();
    let ctx_back_eff: Context = ctx.clone();
    let st_life_bg: AgentClientState = state.clone();
    let st_life_inact: AgentClientState = state.clone();
    let st_life_term: AgentClientState = state.clone();
    let st_deep_link: AgentClientState = state.clone();
    let st_file_drop: AgentClientState = state.clone();
    let (global_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: SystemEventSubscription = SystemEventSubscription::on_background(move || {
            st_life_bg.on_background_pause();
        });
        let _: SystemEventSubscription = SystemEventSubscription::on_inactive(move || {
            st_life_inact.flush_persistent_state_for_lifecycle();
        });
        let _: SystemEventSubscription = SystemEventSubscription::on_terminate(move || {
            st_life_term.flush_persistent_state_for_lifecycle();
        });
        let _: SystemEventSubscription = SystemEventSubscription::on_deep_link(move |uri: &str| {
            let _: bool = st_deep_link.navigate_from_deep_link(uri);
        });
        let _: SystemEventSubscription =
            SystemEventSubscription::on_file_drop(move |drop_evt: &FileDropEvent| {
                if let FileDropEvent::Dropped(paths, _) = drop_evt {
                    let path_bufs: Vec<PathBuf> = paths
                        .iter()
                        .map(|path: &String| PathBuf::from(path))
                        .collect();
                    let _: usize = st_file_drop.handle_external_file_drop(&path_bufs);
                }
            });
        let _: Effect = on!(WorkspaceNoticeEvent => move |ev: &WorkspaceNoticeEvent| {
            let mut next: WorkspaceRuntimeStore = runtime_store_sig.get_untracked();
            next.set_notice_count(next.get_notice_count().saturating_add(1));
            next.set_last_notice_source(ev.get_source().clone());
            next.set_last_notice_message(ev.get_message().clone());
            let _: bool = runtime_store_sig.set(next);
        });
        let _: Effect = watch!((sys_back_sig) => move |seq: u64| {
            if seq != last_back_seq.replace(seq) {
                dispatch_unified_system_back(
                    &st_back,
                    &ctx_back_eff,
                    root_node,
                    tokens,
                    &armed_exit_at_ms,
                    &exit_toast_visible,
                    &exit_toast_slot,
                );
            }
        });
        let _: Effect = watch!((ov_stack_exit_sig) => move |stack: Vec<OverlayLayer>| {
            if !stack.is_empty() {
                armed_exit_ov.set(None);
                if toast_vis_ov.replace(false)
                    && let Some((tid, _)) = toast_slot_ov.get()
                {
                    scene_ov_exit.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(tid) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::None);
                            }
                            tree.cancel_subtree_transitions(tid);
                            tree.mark_dirty(tid, DIRTY_LAYOUT | DIRTY_PAINT);
                        },
                        (),
                    );
                }
            }
        });
        let _: Effect = watch!((vp_sig) => move |vp_sz: Size| {
            let _: bool = vp_mode_sig.set_if_changed(effective_layout_mode(vp_sz.get_width()));
        });
        let _: Effect = watch!(move || {
            let kb_vis: bool = kb_vis_sig.get();
            let raw_kb_h: f32 = kb_h_sig.get();
            let safe_a: SafeAreaInsets = safe_area_sig.get();
            let next_bottom: f32 =
                compute_workspace_keyboard_bottom_padding(kb_vis, raw_kb_h, safe_a.get_bottom());
            handle_kb.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(workspace_shell) {
                        let next_pad: Edges = Edges::new(0.0, 0.0, next_bottom, 0.0);
                        if node.style_ref().get_layout().get_padding() != next_pad {
                            let _: &mut LayoutStyle =
                                node.get_mut_style().get_mut_layout().set_padding(next_pad);
                            let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                            tree.mark_dirty(workspace_shell, dirty_all);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = watch!((snaps_watch_sig) => move |snaps: Vec<PluginStatusSnapshot>| {
            let enabled: bool = snaps.iter().any(|s: &PluginStatusSnapshot| {
                s.get_manifest().get_id() == PLUGIN_ID_BUILTIN_EXPLORER && s.get_enabled()
            });
            let _: bool = explorer_enabled_sig.set_if_changed(enabled);
        });
        let _: Effect = state.get_theme().bind_system_color_scheme(&ctx);
        let _: Effect = watch!((prefs_watch_sig) => move |prefs: UserPreferences| {
            let _: bool = sidebar_w_sig.set_if_changed(prefs.get_sidebar_width_px());
        });
        let _: Effect = watch!((reduced_motion_sig) => move |reduced: bool| {
            ThemeTokens::set_reduced_motion(reduced);
        });
        watch!((mobile_nav_sig) => move |tab_key: String| {
            st_nav_watch.select_mobile_tab(&tab_key);
        })
    });
    let settings_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_settings_modal_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let body: NodeId = view! {
                SettingsModalBody {
                    state: st.clone()
                    tokens: tok
                }
            };
            mount_compact_config_modal(
                st,
                OverlayLayer::SettingsModal,
                t(st.active_locale_untracked(), I18N_KEY_NAV_SETTINGS),
                SHELL_OVERLAY_SETTINGS,
                body,
                tok,
            )
        },
    );
    let tablet_history_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_tablet_history_drawer_open(),
        mount_tablet_history_drawer,
    );
    let mobile_files_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_mobile_files_drawer_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            view! {
                MobileFilesDrawer {
                    state: st.clone()
                    tokens: tok
                }
            }
        },
    );
    let code_modal_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_code_modal_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            view! {
                CodeViewerModal {
                    state: st.clone()
                    tokens: tok
                }
            }
        },
    );
    let palette_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_command_palette_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let body: NodeId = view! {
                CommandPaletteBody {
                    state: st.clone()
                    tokens: tok
                }
            };
            mount_compact_config_modal(
                st,
                OverlayLayer::CommandPalette,
                t(st.active_locale_untracked(), I18N_KEY_PALETTE_TITLE),
                SHELL_OVERLAY_PALETTE,
                body,
                tok,
            )
        },
    );
    let voice_call_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_voice_call_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let st_min: AgentClientState = st.clone();
            let st_spk: AgentClientState = st.clone();
            let st_end: AgentClientState = st.clone();
            let st_mute: AgentClientState = st.clone();
            let st_dl: AgentClientState = st.clone();
            let reduced: bool = is_app_reduced_motion(st);
            let caller_title: String = st
                .get_expanded_voice_call_thread_id()
                .get_untracked()
                .map(|tid: String| st.resolve_voice_call_thread_title(&tid))
                .filter(|name: &String| !name.trim().is_empty())
                .or_else(|| {
                    st.get_model_store()
                        .get_untracked()
                        .active_profile()
                        .map(|p: &ModelProviderProfile| p.get_name().clone())
                        .filter(|name: &String| !name.trim().is_empty())
                })
                .unwrap_or_else(|| VCALL_TITLE.to_string());
            let st_overlay: AgentClientState = st.clone();
            let caller_title_eb: String = caller_title;
            let overlay_eb_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Height::Min(Length::Number(0.0))
            };
            let overlay_content = move || -> NodeId {
                let st_min_c: AgentClientState = st_min.clone();
                let st_spk_c: AgentClientState = st_spk.clone();
                let st_end_c: AgentClientState = st_end.clone();
                let st_mute_c: AgentClientState = st_mute.clone();
                let st_dl_c: AgentClientState = st_dl.clone();
                view! {
                    VoiceCallOverlay {
                        state: st_overlay.clone()
                        snapshot_sig: st_overlay.get_voice_call_snapshot()
                        speaker_sig: st_overlay.get_voice_call_speaker_enabled()
                        audio_route_sig: st_overlay.get_voice_call_audio_route()
                        elapsed_sig: st_overlay.get_voice_call_elapsed_secs()
                        caller_title: caller_title_eb.clone()
                        on_minimize: move |_: &Event| st_min_c.minimize_voice_call()
                        on_toggle_speaker: move |_: &Event| st_spk_c.toggle_voice_call_speaker()
                        on_end_call: move |_: &Event| st_end_c.end_voice_call()
                        on_toggle_mute: move |_: &Event| st_mute_c.toggle_voice_call_mute()
                        on_download_models: move |_: &Event| {
                            let mut snap: VoiceCallSnapshot =
                            st_dl_c.get_voice_call_snapshot().get_untracked();
                            let dl_loc: AppLocale = st_dl_c.active_locale_untracked();
                            let _: &mut VoiceCallSnapshot = snap.set_status_hint(
                                t(dl_loc, I18N_KEY_SHELL_VCALL_DOWNLOADING).to_string(),
                            );
                            let _: bool = st_dl_c.get_voice_call_snapshot().set(snap);
                            st_dl_c.download_default_voice_call_models();
                        }
                        tokens: tok
                        reduced_motion: reduced
                    }
                }
            };
            let mut overlay_boundary: EuvErrorBoundary =
                EuvErrorBoundary::new(EB_NAME_VOICE_CALL_OVERLAY.to_string(), tok)
                    .content(overlay_content);
            let _: &mut EuvErrorBoundary = overlay_boundary.set_style(Some(overlay_eb_style));
            let body: NodeId = overlay_boundary.mount();
            mount_fullscreen_overlay(
                st,
                OverlayLayer::VoiceCallOverlay,
                t(st.active_locale_untracked(), I18N_KEY_VOICE_BTN_CALL),
                SHELL_OVERLAY_VOICE_CALL,
                body,
                false,
                tok,
            )
        },
    );
    let st_mini_pill: AgentClientState = state.clone();
    let mini_pill_eb_style: Style = style! {
        Layout::Position(Position::Absolute)
        Width::Size(Length::Auto)
        Height::Size(Length::Auto)
    };
    let mini_pill_content = move || -> NodeId {
        view! {
            VoiceCallMiniPill {
                state: st_mini_pill.clone()
                tokens: tokens
            }
        }
    };
    let mut mini_pill_boundary: EuvErrorBoundary =
        EuvErrorBoundary::new(EB_NAME_VOICE_CALL_MINI_PILL.to_string(), tokens)
            .content(mini_pill_content);
    let _: &mut EuvErrorBoundary = mini_pill_boundary.set_style(Some(mini_pill_eb_style));
    let voice_call_mini_pill: NodeId = mini_pill_boundary.mount();
    let dynamic_webview_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_dynamic_webview_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tok);
            let raw_title: String = st.get_dynamic_webview_title().get_untracked();
            let title: String = if raw_title.trim().is_empty() {
                t(
                    st.active_locale_untracked(),
                    I18N_KEY_STATE_DEFAULT_WEBVIEW_TITLE,
                )
                .to_string()
            } else {
                raw_title
            };
            let sheet_root: NodeId = view! {
                EuvWebViewSheet {
                    open: st.get_dynamic_webview_open()
                    url: st.get_dynamic_webview_url()
                    title: title
                    tokens: live_tok
                }
            };
            let ctx_wv: Context = Context::current();
            let safe_wv_sig: Signal<SafeAreaInsets> = ctx_wv.get_safe_area();
            let vp_wv_sig: Signal<Size> = ctx_wv.get_viewport_size();
            let scene_wv: SceneHandle = ctx_wv.get_scene().clone();
            let (wv_safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let top_inset: f32 = safe_wv_sig.get().get_top().max(0.0);
                    let vp_h: f32 = vp_wv_sig.get().get_height().max(0.0);
                    let portal_h: Length = Length::Number((vp_h - top_inset).max(0.0));
                    scene_wv.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(sheet_root) {
                                let layout: &mut LayoutStyle =
                                    node.get_mut_style().get_mut_layout();
                                let _: &mut LayoutStyle = layout
                                    .set_top(Some(top_inset))
                                    .set_bottom(Some(0.0))
                                    .set_height(portal_h);
                                tree.mark_dirty(sheet_root, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                })
            });
            ctx_wv.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(sheet_root, wv_safe_scope);
                },
                (),
            );
            sheet_root
        },
    );
    let export_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_export_modal_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let loc: AppLocale = st.active_locale_untracked();
            let body: NodeId = mount_export_modal_body(st, tok);
            mount_compact_config_modal(
                st,
                OverlayLayer::ExportModal,
                t(loc, I18N_KEY_EXPORT_MODAL_TITLE),
                SHELL_OVERLAY_EXPORT,
                body,
                tok,
            )
        },
    );
    let attach_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_attach_modal_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let loc: AppLocale = st.active_locale_untracked();
            let body: NodeId = mount_attach_modal_body(st, tok);
            mount_compact_config_modal(
                st,
                OverlayLayer::AttachModal,
                t(loc, I18N_KEY_ATTACH_MODAL_TITLE),
                SHELL_OVERLAY_ATTACH,
                body,
                tok,
            )
        },
    );
    let topology_fullscreen_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_topology_fullscreen_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            view! {
                TopologyFullscreenModal {
                    state: st.clone()
                    tokens: tok
                }
            }
        },
    );
    let chart_fullscreen_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_chart_fullscreen_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            view! {
                ChartFullscreenModal {
                    state: st.clone()
                    tokens: tok
                }
            }
        },
    );
    let new_chat_picker_overlay: NodeId = mount_new_chat_target_picker_overlay(state, tokens);
    let duo_strip_divider: NodeId = mount_duo_hardware_strip_divider(state, tokens);
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.append_children(
                root_node,
                &[
                    workspace_shell,
                    duo_strip_divider,
                    settings_slot,
                    tablet_history_slot,
                    mobile_files_slot,
                    code_modal_slot,
                    palette_slot,
                    voice_call_slot,
                    voice_call_mini_pill,
                    dynamic_webview_slot,
                    export_slot,
                    attach_slot,
                    topology_fullscreen_slot,
                    chart_fullscreen_slot,
                    new_chat_picker_overlay,
                ],
            );
            tree.attach_scope(root_node, global_scope);
        },
        (),
    );
    root_node
}

/// Mounts a crisp `1px` vertical border along the inner edge of an iPhone Duo hardware strip (`safe_right >= 52dp` or `safe_left >= 52dp`) so top header and bottom composer hairlines connect cleanly into a framed workspace edge.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state providing live theme tokens.
/// - `ThemeTokens` - Initial design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted fixed vertical hardware-strip divider node.
#[must_use]
fn mount_duo_hardware_strip_divider(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let ctx: Context = Context::current();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let theme_state: UiThemeState = state.get_theme().clone();
    let _: ThemeTokens = tokens;
    let divider_style = move || -> Style {
        let vp: Size = vp_sig.get();
        let safe: SafeAreaInsets = safe_sig.get();
        let live: ThemeTokens = theme_state.get_tokens().get();
        let border_w: f32 = live.get_geometry().get_border_width().max(1.0);
        let right_inset: f32 = safe.get_right().max(0.0);
        let left_inset: f32 = safe.get_left().max(0.0);
        let div_x_opt: Option<f32> = if right_inset >= SHELL_DUO_RAIL_MIN_INSET_PX
            && (right_inset - left_inset) >= 24.0
        {
            Some((vp.get_width() - right_inset).max(0.0))
        } else if left_inset >= SHELL_DUO_RAIL_MIN_INSET_PX && (left_inset - right_inset) >= 24.0 {
            Some((left_inset - border_w).max(0.0))
        } else {
            None
        };
        let Some(div_x) = div_x_opt else {
            return style! {
                Layout::Display(Display::None)
                Interact::PointerEvents(PointerEvents::None)
            };
        };
        style! {
            Layout::Display(Display::Flex)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), None, None, Some(div_x)))
            Width::Size(Length::Number(border_w))
            Height::Size(Length::Percent(100.0))
            Paint::Background(live.get_palette().get_border())
            Interact::PointerEvents(PointerEvents::None)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME + 2))
        }
    };
    let divider_a11y: String = t(
        state.active_locale_untracked(),
        I18N_KEY_SHELL_A11Y_DUO_RAIL_DIVIDER,
    )
    .to_string();
    view! {
        view {
            bind_style: divider_style
            a11y_label: divider_a11y
        }
    }
}
