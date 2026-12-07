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
    match glyph {
        AppIconGlyph::Sun => {
            draw_euv_icon(EuvIconName::Sun, bounds, dl, color);
            return;
        }
        AppIconGlyph::Moon => {
            draw_euv_icon(EuvIconName::Moon, bounds, dl, color);
            return;
        }
        AppIconGlyph::Refresh => {
            draw_euv_icon(EuvIconName::Refresh, bounds, dl, color);
            return;
        }
        AppIconGlyph::Close => {
            draw_euv_icon(EuvIconName::Close, bounds, dl, color);
            return;
        }
        AppIconGlyph::Menu => {
            draw_euv_icon(EuvIconName::Menu, bounds, dl, color);
            return;
        }
        AppIconGlyph::Trash => {
            draw_euv_icon(EuvIconName::Trash, bounds, dl, color);
            return;
        }
        _ => {}
    }
    let width_val: f32 = bounds.get_width().max(8.0);
    let height_val: f32 = bounds.get_height().max(8.0);
    let side: f32 = width_val.min(height_val);
    let ox: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let oy: f32 = bounds.get_y() + (height_val - side) * 0.5;
    let u: f32 = side / 16.0;
    let sw: f32 = (side * 0.11).clamp(1.25, 2.0);
    let pt = |px: f32, py: f32| -> Point { Point::new(ox + px * u, oy + py * u) };
    let seg = |list: &mut DisplayList, ax: f32, ay: f32, bx: f32, by: f32| {
        list.push(DrawCommand::Line {
            from: pt(ax, ay),
            to: pt(bx, by),
            color,
            width: sw,
        });
    };
    match glyph {
        AppIconGlyph::Sidebar => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.0 * u, oy + 2.5 * u, 12.0 * u, 11.0 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((2.0 * u).max(1.5)),
                border: Border::new(sw, color),
            });
            seg(dl, 6.0, 2.8, 6.0, 13.2);
        }
        AppIconGlyph::Files => {
            seg(dl, 2.0, 3.6, 6.4, 3.6);
            seg(dl, 6.4, 3.6, 7.8, 5.2);
            seg(dl, 7.8, 5.2, 14.0, 5.2);
            seg(dl, 14.0, 5.2, 14.0, 12.8);
            seg(dl, 14.0, 12.8, 2.0, 12.8);
            seg(dl, 2.0, 12.8, 2.0, 3.6);
        }
        AppIconGlyph::Cpu => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 4.4 * u, oy + 4.4 * u, 7.2 * u, 7.2 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.6 * u).max(1.0)),
                border: Border::new(sw, color),
            });
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 6.8 * u, oy + 6.8 * u, 2.4 * u, 2.4 * u),
                color,
                radius: CornerRadius::all((0.6 * u).max(0.5)),
                border: Border::default(),
            });
            seg(dl, 6.2, 2.0, 6.2, 4.4);
            seg(dl, 9.8, 2.0, 9.8, 4.4);
            seg(dl, 6.2, 11.6, 6.2, 14.0);
            seg(dl, 9.8, 11.6, 9.8, 14.0);
            seg(dl, 2.0, 6.2, 4.4, 6.2);
            seg(dl, 2.0, 9.8, 4.4, 9.8);
            seg(dl, 11.6, 6.2, 14.0, 6.2);
            seg(dl, 11.6, 9.8, 14.0, 9.8);
        }
        AppIconGlyph::Gear => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 5.4 * u, oy + 5.4 * u, 5.2 * u, 5.2 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(2.6 * u),
                border: Border::new(sw, color),
            });
            let dirs: [(f32, f32); 8] = [
                (1.0, 0.0),
                (0.707, 0.707),
                (0.0, 1.0),
                (-0.707, 0.707),
                (-1.0, 0.0),
                (-0.707, -0.707),
                (0.0, -1.0),
                (0.707, -0.707),
            ];
            for (dx, dy) in dirs.into_iter() {
                seg(
                    dl,
                    8.0 + dx * 3.8,
                    8.0 + dy * 3.8,
                    8.0 + dx * 6.0,
                    8.0 + dy * 6.0,
                );
            }
        }
        AppIconGlyph::Plus => {
            seg(dl, 3.2, 8.0, 12.8, 8.0);
            seg(dl, 8.0, 3.2, 8.0, 12.8);
        }
        AppIconGlyph::Chat => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.2 * u, oy + 2.6 * u, 11.6 * u, 8.6 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((2.4 * u).max(1.5)),
                border: Border::new(sw, color),
            });
            seg(dl, 4.8, 11.2, 3.6, 13.6);
            seg(dl, 3.6, 13.6, 7.2, 11.2);
        }
        AppIconGlyph::Clock => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.2 * u, oy + 2.2 * u, 11.6 * u, 11.6 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(5.8 * u),
                border: Border::new(sw, color),
            });
            seg(dl, 8.0, 4.6, 8.0, 8.0);
            seg(dl, 8.0, 8.0, 10.8, 9.6);
        }
        AppIconGlyph::Terminal => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.0 * u, oy + 2.6 * u, 12.0 * u, 10.8 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((2.0 * u).max(1.5)),
                border: Border::new(sw, color),
            });
            seg(dl, 4.6, 5.8, 7.2, 8.0);
            seg(dl, 7.2, 8.0, 4.6, 10.2);
            seg(dl, 8.4, 10.2, 11.4, 10.2);
        }
        AppIconGlyph::Swarm => {
            seg(dl, 8.0, 4.2, 4.0, 11.4);
            seg(dl, 8.0, 4.2, 12.0, 11.4);
            seg(dl, 4.0, 11.4, 12.0, 11.4);
            let nodes: [(f32, f32); 3] = [(8.0, 3.8), (3.8, 11.8), (12.2, 11.8)];
            for (nx, ny) in nodes.into_iter() {
                dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(ox + (nx - 1.9) * u, oy + (ny - 1.9) * u, 3.8 * u, 3.8 * u),
                    color,
                    radius: CornerRadius::all(1.9 * u),
                    border: Border::default(),
                });
            }
        }
        AppIconGlyph::Rules => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 3.0 * u, oy + 2.2 * u, 10.0 * u, 11.6 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.8 * u).max(1.0)),
                border: Border::new(sw, color),
            });
            seg(dl, 5.4, 5.4, 10.6, 5.4);
            seg(dl, 5.4, 8.0, 10.6, 8.0);
            seg(dl, 5.4, 10.6, 9.2, 10.6);
        }
        AppIconGlyph::Memory => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.6 * u, oy + 2.4 * u, 10.8 * u, 4.0 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.8 * u).max(1.0)),
                border: Border::new(sw, color),
            });
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.6 * u, oy + 6.4 * u, 10.8 * u, 3.8 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.4 * u).max(1.0)),
                border: Border::new(sw, color),
            });
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.6 * u, oy + 10.0 * u, 10.8 * u, 3.8 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.8 * u).max(1.0)),
                border: Border::new(sw, color),
            });
        }
        AppIconGlyph::Search | AppIconGlyph::Palette => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.4 * u, oy + 2.4 * u, 8.2 * u, 8.2 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(4.1 * u),
                border: Border::new(sw, color),
            });
            seg(dl, 9.6, 9.6, 13.6, 13.6);
        }
        AppIconGlyph::Replay => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.4 * u, oy + 2.4 * u, 11.2 * u, 11.2 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((2.2 * u).max(1.5)),
                border: Border::new(sw, color),
            });
            seg(dl, 6.2, 5.0, 11.2, 8.0);
            seg(dl, 11.2, 8.0, 6.2, 11.0);
            seg(dl, 6.2, 5.0, 6.2, 11.0);
        }
        AppIconGlyph::Plugins => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.2 * u, oy + 2.2 * u, 5.0 * u, 5.0 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.2 * u).max(1.0)),
                border: Border::new(sw, color),
            });
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 8.8 * u, oy + 2.2 * u, 5.0 * u, 5.0 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.2 * u).max(1.0)),
                border: Border::new(sw, color),
            });
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.2 * u, oy + 8.8 * u, 5.0 * u, 5.0 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.2 * u).max(1.0)),
                border: Border::new(sw, color),
            });
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 8.8 * u, oy + 8.8 * u, 5.0 * u, 5.0 * u),
                color,
                radius: CornerRadius::all((1.2 * u).max(1.0)),
                border: Border::default(),
            });
        }
        AppIconGlyph::Lock => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 3.2 * u, oy + 7.2 * u, 9.6 * u, 6.6 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.6 * u).max(1.0)),
                border: Border::new(sw, color),
            });
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 5.2 * u, oy + 2.4 * u, 5.6 * u, 5.2 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((2.6 * u).max(1.5)),
                border: Border::new(sw, color),
            });
        }
        AppIconGlyph::Sparkles => {
            seg(dl, 8.0, 2.0, 8.0, 14.0);
            seg(dl, 2.0, 8.0, 14.0, 8.0);
            seg(dl, 4.2, 4.2, 11.8, 11.8);
            seg(dl, 11.8, 4.2, 4.2, 11.8);
        }
        AppIconGlyph::Voice => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 5.8 * u, oy + 2.0 * u, 4.4 * u, 6.8 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((2.2 * u).max(1.5)),
                border: Border::new(sw, color),
            });
            seg(dl, 4.0, 7.2, 4.0, 9.4);
            seg(dl, 4.0, 9.4, 8.0, 11.2);
            seg(dl, 8.0, 11.2, 12.0, 9.4);
            seg(dl, 12.0, 9.4, 12.0, 7.2);
            seg(dl, 8.0, 11.2, 8.0, 13.8);
            seg(dl, 5.4, 13.8, 10.6, 13.8);
        }
        AppIconGlyph::Volume => {
            seg(dl, 2.2, 6.2, 5.2, 6.2);
            seg(dl, 5.2, 6.2, 8.6, 3.2);
            seg(dl, 8.6, 3.2, 8.6, 12.8);
            seg(dl, 8.6, 12.8, 5.2, 9.8);
            seg(dl, 5.2, 9.8, 2.2, 9.8);
            seg(dl, 2.2, 9.8, 2.2, 6.2);
            seg(dl, 10.6, 5.8, 11.8, 8.0);
            seg(dl, 11.8, 8.0, 10.6, 10.2);
            seg(dl, 12.6, 4.2, 14.2, 8.0);
            seg(dl, 14.2, 8.0, 12.6, 11.8);
        }
        AppIconGlyph::Sun
        | AppIconGlyph::Moon
        | AppIconGlyph::Refresh
        | AppIconGlyph::Close
        | AppIconGlyph::Menu
        | AppIconGlyph::Trash => {}
    }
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
pub fn app_icon_glyph_for_key(key: &str) -> AppIconGlyph {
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
        _ => AppIconGlyph::Sparkles,
    }
}

/// Mounts a compact square vector-icon action button with hover feedback and accessible label.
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
    F: Fn(&UiEvent) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let base_fg: Color = pal.get_foreground();
    let icon_side: f32 = (size_px - 10.0).max(12.0);
    let btn_style: Style = style! {
        Width(Length::Px(size_px))
        Height(Length::Px(size_px))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Radius(geo.get_radius_md())
        Background(COLOR_TRANSPARENT)
        Border::new(geo.get_border_width(), pal.get_border())
        CursorIcon::Pointer
        FlexShrink(0.0)
    };
    let hover_style: Style = style! {
        Background(pal.get_accent())
        Border::new(geo.get_border_width(), pal.get_border())
    };
    let icon_style: Style = style! {
        Width(Length::Px(icon_side))
        Height(Length::Px(icon_side))
        PointerEvents::None
    };
    let paint_glyph = move |bounds: Rect, dl: &mut DisplayList| {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let fg: Color = remap_theme_color(base_fg, tokens, live_tok);
        draw_app_icon_glyph(glyph, bounds, dl, fg);
    };
    let label_str: String = a11y_label.to_string();
    let btn_node: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: label_str
            on_click: on_click
            canvas {
                style: icon_style
                painter: paint_glyph
            }
        }
    };
    let ctx: Context = current_context();
    let hover_paint: PaintStyle = hover_style.get_paint();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    btn_node
}

/// Mounts an auto-fit compact configuration modal with safe-area backdrop padding, LIFO overlay stack support, and zero excess vertical whitespace.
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
    let mut ctx: Context = current_context();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let open: Signal<bool> = state.overlay_signal(layer);
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_safe_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0) + SPACE_MD,
        init_safe.get_right().max(0.0) + SPACE_MD,
        init_safe.get_bottom().max(0.0) + SPACE_MD,
        init_safe.get_left().max(0.0) + SPACE_MD,
    );
    let init_open: bool = open.get_untracked();
    let st_close: AgentClientState = state.clone();
    let on_close = move |_: &UiEvent| {
        st_close.close_overlay(layer);
    };
    let close_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        EXP_BTN_CLOSE_MODAL,
        SHELL_ICON_BTN_SM_PX,
        init_tok,
        on_close,
    );
    let title_style: Style = style! {
        FontSize(geo.get_font_body() + 1.0)
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        Overflow::Hidden
        TextOverflow::Ellipsis
    };
    let title_text: String = title.to_string();
    let header_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Background(pal.get_card())
        FlexShrink(0.0)
    };
    let header_row: NodeId = view! {
        row {
            style: header_style
            text {
                style: title_style
                { title_text.clone() }
            }
            { close_btn }
        }
    };
    let divider: NodeId = EuvDivider::horizontal(init_tok).mount();
    let body_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexShrink(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Padding(Edges::all(SPACE_MD))
        Background(pal.get_card())
        Overflow::Scroll
    };
    let body_wrap: NodeId = view! {
        scroll {
            style: body_wrap_style
            { body }
        }
    };
    let portal_style: Style = style! {
        Position::Fixed
        Inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        Padding(init_safe_pad)
        JustifyContent::Center
        AlignItems::Center
        Background(pal.get_overlay())
        if init_open { PointerEvents::Auto } else { PointerEvents::None }
        StopScrollPropagation(true)
        ZIndex(Z_INDEX_MODAL + 10)
        if init_open { Display::Flex } else { Display::None }
    };
    let dismiss_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        JustifyContent::Center
        AlignItems::Center
    };
    let dialog_style: Style = style! {
        Width(Length::Percent(92.0))
        MaxWidth(Length::Px(SHELL_CONFIG_MODAL_MAX_WIDTH_PX))
        MaxHeight(Length::Percent(84.0))
        FlexDirection::Column
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_xl())
        Overflow::Hidden
        geo.get_shadow_lg()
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
    ctx.on_click(dismiss_wrap, move |ui_event: &UiEvent| {
        if ui_event.get_target() == dismiss_wrap {
            st_dismiss.close_overlay(layer);
        }
    });
    let _ = dialog;
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let overlay_label: String = overlay_name.to_string();
    let (modal_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = EuvOverlayStack::bind_signal(open, &overlay_label, Z_INDEX_MODAL);
        let _: Effect = Effect::new(move || {
            let next_z: i32 = st_z.overlay_z_index(layer);
            handle_z.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_z_index(next_z);
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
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
        });
        Effect::new(move || {
            let is_open: bool = st_vis.is_layer_visible(layer);
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if !is_open {
                        tree.clear_subtree_hover(backdrop);
                        tree.set_scroll_offset(body_wrap, Point::default());
                    }
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if is_open {
                                Display::Flex
                            } else {
                                Display::None
                            });
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_pointer_events(if is_open {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            });
                        tree.mark_dirty(backdrop, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(backdrop, modal_scope);
        },
        (),
    );
    attach_live_theme_remap(state, backdrop, init_tok);
    backdrop
}

/// Mounts the safe-area LIFO stack-managed Tablet Conversation History left slide-over drawer.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted stack-managed slide-over drawer portal handle.
#[must_use]
pub(crate) fn mount_tablet_history_drawer(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mut ctx: Context = current_context();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let open: Signal<bool> = state.get_tablet_history_drawer_open();
    let init_open: bool = open.get_untracked();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_safe_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0),
        init_safe.get_right().max(0.0),
        init_safe.get_bottom().max(0.0),
        init_safe.get_left().max(0.0),
    );
    let st_close: AgentClientState = state.clone();
    let on_close = move |_: &UiEvent| {
        st_close.close_overlay(OverlayLayer::TabletHistoryDrawer);
    };
    let close_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        EXP_BTN_CLOSE_MODAL,
        SHELL_ICON_BTN_SM_PX,
        init_tok,
        on_close,
    );
    let title_style: Style = style! {
        FontSize(geo.get_font_body())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let hdr_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM))
        Background(pal.get_card())
        FlexShrink(0.0)
    };
    let hdr_row: NodeId = view! {
        row {
            style: hdr_style
            text {
                style: title_style
                { SHELL_DRAWER_HISTORY_TITLE }
            }
            { close_btn }
        }
    };
    let hdr_div: NodeId = EuvDivider::horizontal(init_tok).mount();
    let history_body: NodeId = mount_history_pane(state, init_tok);
    let body_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Overflow::Hidden
    };
    let panel_style: Style = style! {
        Width(Length::Px(LEFT_HISTORY_WIDTH_PX + 24.0))
        MaxWidth(Length::Percent(86.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Overflow::Hidden
        geo.get_shadow_lg()
    };
    let dismiss_row_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Row
        JustifyContent::Start
        AlignItems::Stretch
    };
    let portal_style: Style = style! {
        Position::Fixed
        Inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        Padding(init_safe_pad)
        FlexDirection::Column
        Background(pal.get_overlay())
        if init_open { PointerEvents::Auto } else { PointerEvents::None }
        StopScrollPropagation(true)
        ZIndex(Z_INDEX_DRAWER)
        if init_open { Display::Flex } else { Display::None }
    };
    let mut dismiss_row: NodeId = NodeId::default();
    let mut panel: NodeId = NodeId::default();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            row {
                node_ref: dismiss_row
                style: dismiss_row_style
                column {
                    node_ref: panel
                    style: panel_style
                    role: A11yRole::Dialog
                    a11y_label: SHELL_DRAWER_HISTORY_TITLE.to_string()
                    { hdr_row }
                    { hdr_div }
                    column {
                        style: body_wrap_style
                        { history_body }
                    }
                }
            }
        }
    };
    let st_dismiss: AgentClientState = state.clone();
    ctx.on_click(dismiss_row, move |ui_event: &UiEvent| {
        if ui_event.get_target() == dismiss_row {
            st_dismiss.close_overlay(OverlayLayer::TabletHistoryDrawer);
        }
    });
    let _ = panel;
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let (drawer_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect =
            EuvOverlayStack::bind_signal(open, SHELL_OVERLAY_TABLET_HISTORY, Z_INDEX_DRAWER);
        let _: Effect = Effect::new(move || {
            let next_z: i32 = st_z.overlay_z_index(OverlayLayer::TabletHistoryDrawer);
            handle_z.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_z_index(next_z);
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = Edges::new(
                safe.get_top().max(0.0),
                safe.get_right().max(0.0),
                safe.get_bottom().max(0.0),
                safe.get_left().max(0.0),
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
        });
        Effect::new(move || {
            let is_open: bool = st_vis.is_layer_visible(OverlayLayer::TabletHistoryDrawer);
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if !is_open {
                        tree.clear_subtree_hover(backdrop);
                    }
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if is_open {
                                Display::Flex
                            } else {
                                Display::None
                            });
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_pointer_events(if is_open {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            });
                        tree.mark_dirty(
                            backdrop,
                            DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT | DIRTY_PAINT,
                        );
                    }
                },
                (),
            );
        })
    });
    attach_live_theme_remap(state, backdrop, init_tok);
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(backdrop, drawer_scope);
        },
        (),
    );
    backdrop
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
    let ctx: Context = current_context();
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
                    remap_subtree_theme_in_place(tree, target_node, old_tok, next_tok);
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

/// Mounts the unified Codex-style top header bar adapting cleanly to `Desktop`, `Tablet`, and `Mobile` viewports.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `WorkspaceViewportMode` - Active responsive breakpoint tier.
/// - `f32` - Top OS safe-area inset in logical pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted header bar handle.
#[must_use]
pub(crate) fn mount_workspace_header(
    state: &AgentClientState,
    tokens: ThemeTokens,
    vp_mode: WorkspaceViewportMode,
    safe_top: f32,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let st_ctx: AgentClientState = state.clone();
    let active_vid_sig: Signal<String> = state.get_active_plugin_view_id();
    let snaps_title_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let active_thread_sig: Signal<String> = state.get_active_thread_id();
    let threads_sig: Signal<Vec<AgentConversationThread>> = state.get_threads();
    let build_context_title = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let _active_tid: String = active_thread_sig.get();
        let _threads: Vec<AgentConversationThread> = threads_sig.get();
        let active_vid: String = active_vid_sig.get();
        let snaps: Vec<PluginStatusSnapshot> = snaps_title_sig.get();
        let context_label: String = if active_vid == VIEW_ID_CORE_CHAT {
            st_ctx.active_thread_title()
        } else {
            snaps
                .iter()
                .find_map(|snap: &PluginStatusSnapshot| {
                    snap.get_manifest()
                        .get_views()
                        .iter()
                        .find(|v: &&PluginViewSpec| v.get_id().as_str() == active_vid.as_str())
                        .map(|v: &PluginViewSpec| v.get_title().clone())
                })
                .unwrap_or_else(|| active_vid.clone())
        };
        let title_text: String = if context_label.is_empty() {
            APP_BRAND_NAME.to_string()
        } else {
            context_label
        };
        let title_style: Style = style! {
            FontSize(lg.get_font_body())
            FontWeight::SemiBold
            TextColor(lp.get_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
        };
        let node: NodeId = view! {
            text {
                style: title_style
                { title_text }
            }
        };
        vec![node]
    };
    let title_host_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
    };
    let brand_node: NodeId = view! {
        row {
            style: title_host_style
            bind_children: build_context_title
        }
    };
    let st_left_toggle: AgentClientState = state.clone();
    let on_left_toggle = move |_: &UiEvent| match vp_mode {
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
    let history_btn: NodeId = mount_icon_action_btn(
        left_glyph,
        SHELL_BTN_HISTORY,
        SHELL_ICON_BTN_SIZE_PX,
        tokens,
        on_left_toggle,
    );
    let perm_sig: Signal<PermissionPolicy> = state.get_permission_policy();
    let build_yolo_indicator = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        if !perm_sig.get().get_mode().is_yolo() {
            return Vec::new();
        }
        let badge: NodeId = view! {
            EuvBadge {
                label: SHELL_BADGE_YOLO_ACTIVE.to_string()
                tokens: live_tok
                tone: EuvTone::Warning
            }
        };
        vec![badge]
    };
    let slot_row_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let yolo_slot: NodeId = view! {
        row {
            style: slot_row_style
            bind_children: build_yolo_indicator
        }
    };
    let st_theme: AgentClientState = state.clone();
    let theme_mode_sig: Memo<ThemeTokens> = state.get_theme().get_tokens();
    let build_theme_btn_slot = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = theme_mode_sig.get();
        let glyph: AppIconGlyph = if live_tok.get_mode() == ThemeMode::Dark {
            AppIconGlyph::Sun
        } else {
            AppIconGlyph::Moon
        };
        let st_t: AgentClientState = st_theme.clone();
        let on_theme = move |_: &UiEvent| {
            st_t.toggle_theme_mode();
        };
        let btn: NodeId = mount_icon_action_btn(
            glyph,
            SHELL_BTN_THEME,
            SHELL_ICON_BTN_SIZE_PX,
            live_tok,
            on_theme,
        );
        vec![btn]
    };
    let theme_slot_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
    };
    let theme_btn: NodeId = view! {
        row {
            style: theme_slot_style
            bind_children: build_theme_btn_slot
        }
    };
    let right_open_sig: Signal<bool> = state.get_right_pane_open();
    let snaps_hdr_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let st_hdr_plugins: AgentClientState = state.clone();
    let build_plugin_header_btns = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let snaps: Vec<PluginStatusSnapshot> = snaps_hdr_sig.get();
        let mut btns: Vec<NodeId> = Vec::new();
        let palette_on: bool = snaps.iter().any(|s: &PluginStatusSnapshot| {
            s.get_manifest().get_id() == PLUGIN_ID_BUILTIN_COMMAND_PALETTE && s.get_enabled()
        });
        if palette_on {
            let st_pal: AgentClientState = st_hdr_plugins.clone();
            let on_palette = move |_: &UiEvent| {
                st_pal.toggle_overlay(OverlayLayer::CommandPalette);
            };
            let pal_btn: NodeId = mount_icon_action_btn(
                AppIconGlyph::Palette,
                SHELL_BTN_PALETTE,
                SHELL_ICON_BTN_SIZE_PX,
                live_tok,
                on_palette,
            );
            btns.push(pal_btn);
        }
        let explorer_on: bool = snaps.iter().any(|s: &PluginStatusSnapshot| {
            s.get_manifest().get_id() == PLUGIN_ID_BUILTIN_EXPLORER && s.get_enabled()
        });
        if explorer_on {
            let st_right_toggle: AgentClientState = st_hdr_plugins.clone();
            let on_right_toggle = move |_: &UiEvent| {
                if vp_mode == WorkspaceViewportMode::Mobile {
                    st_right_toggle.toggle_overlay(OverlayLayer::MobileFilesDrawer);
                } else {
                    let cur: bool = right_open_sig.get_untracked();
                    let _: bool = right_open_sig.set_if_changed(!cur);
                }
            };
            let files_btn: NodeId = mount_icon_action_btn(
                AppIconGlyph::Files,
                SHELL_BTN_FILES,
                SHELL_ICON_BTN_SIZE_PX,
                live_tok,
                on_right_toggle,
            );
            btns.push(files_btn);
        }
        btns
    };
    let plugin_hdr_slot_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let plugin_hdr_slot: NodeId = view! {
        row {
            style: plugin_hdr_slot_style
            bind_children: build_plugin_header_btns
        }
    };
    let left_group_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_SM)
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
    };
    let right_group_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let top_pad: f32 = safe_top.max(0.0) + 6.0;
    let header_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        Padding(Edges::new(top_pad, SPACE_MD, 6.0, SPACE_SM))
        Background(pal.get_card())
        FlexShrink(0.0)
    };
    let header_row: NodeId = view! {
        row {
            style: header_style
            row {
                style: left_group_style
                { history_btn }
                { brand_node }
            }
            row {
                style: right_group_style
                { yolo_slot }
                { theme_btn }
                { plugin_hdr_slot }
            }
        }
    };
    let ctx_hdr: Context = current_context();
    let handle_hdr_safe: SceneHandle = ctx_hdr.get_scene().clone();
    let (hdr_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_top: f32 = safe_sig.get().get_top().max(0.0) + 6.0;
            handle_hdr_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(header_row) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_padding(Edges::new(next_top, SPACE_MD, 6.0, SPACE_SM));
                        tree.mark_dirty(header_row, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    let bottom_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    let header_wrap: NodeId = view! {
        column {
            style: wrap_style
            { header_row }
            { bottom_divider }
        }
    };
    ctx_hdr.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(header_wrap, hdr_scope);
        },
        (),
    );
    header_wrap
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
    let pal: ThemePalette = tokens.get_palette();
    let active_vid_sig: Signal<String> = state.get_active_plugin_view_id();
    let is_compact: bool = vp_mode == WorkspaceViewportMode::Mobile;
    let st_body: AgentClientState = state.clone();
    let build_center_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let active_vid: String = active_vid_sig.get();
        let child: NodeId =
            mount_plugin_view(&active_vid, &st_body, live_tok, is_compact, vp_height);
        vec![child]
    };
    let body_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
    };
    let body_host: NodeId = view! {
        column {
            style: body_host_style
            bind_children: build_center_body
        }
    };
    let stage_style: Style = style! {
        FlexGrow(1.0)
        MinWidth(Length::Px(0.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
        Overflow::Hidden
    };
    view! {
        column {
            style: stage_style
            { body_host }
        }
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
    let slot_style: Style = style! {
        Position::Absolute
        Width(Length::Px(0.0))
        Height(Length::Px(0.0))
    };
    let slot: NodeId = view! {
        column {
            style: slot_style
        }
    };
    let mounted: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let st_clone: AgentClientState = state.clone();
    let ctx: Context = current_context();
    let ov_ctx: Context = ctx.clone();
    let (lazy_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if !open_sig.get() || mounted.get() {
                return;
            }
            mounted.set(true);
            let live_tok: ThemeTokens = untracked(|| st_clone.get_theme().get_tokens().get());
            let overlay_node: NodeId =
                with_context(ov_ctx.clone(), || build_overlay(&st_clone, live_tok));
            ov_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let dirty: u16 = DIRTY_CHILDREN + DIRTY_LAYOUT + DIRTY_PAINT;
                    tree.append_child(slot, overlay_node);
                    tree.mark_dirty(slot, dirty);
                },
                (),
            );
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

/// Mounts the complete single-page Codex-style responsive workspace root adapting across Desktop, Tablet, and Mobile viewports.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `NodeId` - Root scene node handle.
#[must_use]
pub fn mount_agent_root(state: &AgentClientState) -> NodeId {
    provide_theme(state.get_theme().clone());
    let tokens: ThemeTokens = untracked(|| state.get_theme().get_tokens().get());
    let pal: ThemePalette = tokens.get_palette();
    let vp_sig: Signal<Size> = use_viewport_size();
    let (safe_area_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let reduced_motion_sig: Signal<bool> = state.get_reduced_motion();
    let mobile_nav_sig: Signal<String> = state.get_mobile_nav_key();
    let snaps_watch_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let prefs_watch_sig: Signal<UserPreferences> = state.get_user_preferences();
    let st_nav_watch: AgentClientState = state.clone();
    let st_back: AgentClientState = state.clone();
    let vp_mode_sig: Signal<WorkspaceViewportMode> = Signal::new(
        AgentClientState::classify_viewport(vp_sig.get_untracked().get_width()),
    );
    let explorer_enabled_sig: Signal<bool> =
        Signal::new(state.is_plugin_enabled(PLUGIN_ID_BUILTIN_EXPLORER));
    let sidebar_w_sig: Signal<f32> = Signal::new(
        state
            .get_user_preferences()
            .get_untracked()
            .get_sidebar_width_px(),
    );
    let (global_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: SystemEventSubscription = on_system_back(move || {
            let _: bool = st_back.pop_top_overlay();
        });
        let _: Effect = Effect::new(move || {
            let next_mode: WorkspaceViewportMode =
                AgentClientState::classify_viewport(vp_sig.get().get_width());
            let _: bool = vp_mode_sig.set_if_changed(next_mode);
        });
        let _: Effect = Effect::new(move || {
            let snaps: Vec<PluginStatusSnapshot> = snaps_watch_sig.get();
            let enabled: bool = snaps.iter().any(|s: &PluginStatusSnapshot| {
                s.get_manifest().get_id() == PLUGIN_ID_BUILTIN_EXPLORER && s.get_enabled()
            });
            let _: bool = explorer_enabled_sig.set_if_changed(enabled);
        });
        let _: Effect = Effect::new(move || {
            let width_px: f32 = prefs_watch_sig.get().get_sidebar_width_px();
            let _: bool = sidebar_w_sig.set_if_changed(width_px);
        });
        let _: Effect = Effect::new(move || {
            set_reduced_motion(reduced_motion_sig.get());
        });
        Effect::new(move || {
            let tab_key: String = mobile_nav_sig.get();
            st_nav_watch.select_mobile_tab(&tab_key);
        })
    });
    let st_shell: AgentClientState = state.clone();
    let left_open_sig: Signal<bool> = state.get_left_pane_open();
    let right_open_sig: Signal<bool> = state.get_right_pane_open();
    let code_open_sig: Signal<bool> = state.get_code_modal_open();
    let mobile_pane_sig: Signal<MobileWorkspacePane> = state.get_mobile_pane();
    let build_responsive_workspace = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let vp_mode: WorkspaceViewportMode = vp_mode_sig.get();
        let vp: Size = vp_sig.get_untracked();
        let safe: SafeAreaInsets = safe_area_sig.get_untracked();
        let header: NodeId = mount_workspace_header(&st_shell, live_tok, vp_mode, safe.get_top());
        match vp_mode {
            WorkspaceViewportMode::Desktop => {
                let show_left: bool = left_open_sig.get();
                let show_right: bool = right_open_sig.get() && explorer_enabled_sig.get();
                let show_code: bool = code_open_sig.get() && explorer_enabled_sig.get();
                let body_row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexGrow(1.0)
                    MinHeight(Length::Px(0.0))
                    FlexDirection::Row
                };
                let st_key_d: AgentClientState = st_shell.clone();
                let on_key_d = move |ui_event: &UiEvent| {
                    if let UiEventKind::KeyDown(KeyCode::Character('k' | 'K'), mods) =
                        ui_event.get_kind()
                        && (mods.get_meta() || mods.get_ctrl())
                        && st_key_d.is_plugin_enabled(PLUGIN_ID_BUILTIN_COMMAND_PALETTE)
                    {
                        st_key_d.toggle_overlay(OverlayLayer::CommandPalette);
                    }
                };
                let body_row: NodeId = view! {
                    row {
                        style: body_row_style
                        on_key: on_key_d
                    }
                };
                let left_w: f32 = if show_code {
                    210.0
                } else {
                    sidebar_w_sig.get()
                };
                let left_nodes: Option<(NodeId, NodeId)> = if show_left {
                    let left_wrap_style: Style = style! {
                        Width(Length::Px(left_w))
                        Height(Length::Percent(100.0))
                        FlexShrink(0.0)
                    };
                    let inner: NodeId = mount_history_pane(&st_shell, live_tok);
                    let wrap: NodeId = view! {
                        column {
                            style: left_wrap_style
                            { inner }
                        }
                    };
                    let divider: NodeId = EuvDivider::vertical(live_tok).mount();
                    Some((wrap, divider))
                } else {
                    None
                };
                let center_node: NodeId =
                    mount_center_stage(&st_shell, live_tok, vp_mode, vp.get_height());
                let tree_w: f32 = if show_code {
                    220.0
                } else {
                    RIGHT_TREE_WIDTH_DESKTOP_PX
                };
                let right_nodes: Option<(NodeId, NodeId)> = if show_right {
                    let right_wrap_style: Style = style! {
                        Width(Length::Px(tree_w))
                        Height(Length::Percent(100.0))
                        FlexShrink(0.0)
                    };
                    let inner: NodeId = mount_code_tree_pane(&st_shell, live_tok);
                    let wrap: NodeId = view! {
                        column {
                            style: right_wrap_style
                            { inner }
                        }
                    };
                    let divider: NodeId = EuvDivider::vertical(live_tok).mount();
                    Some((divider, wrap))
                } else {
                    None
                };
                let code_nodes: Option<(NodeId, NodeId)> = if show_code {
                    let code_wrap_style: Style = style! {
                        FlexGrow(1.15)
                        FlexShrink(1.0)
                        MinWidth(Length::Px(0.0))
                        Height(Length::Percent(100.0))
                        FlexDirection::Column
                        Overflow::Hidden
                    };
                    let editor: NodeId = mount_code_editor_surface(&st_shell, live_tok, false);
                    let wrap: NodeId = view! {
                        column {
                            style: code_wrap_style
                            { editor }
                        }
                    };
                    let divider: NodeId = EuvDivider::vertical(live_tok).mount();
                    Some((divider, wrap))
                } else {
                    None
                };
                let ctx: Context = current_context();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some((left_n, left_div)) = left_nodes {
                            tree.append_child(body_row, left_n);
                            tree.append_child(body_row, left_div);
                        }
                        tree.append_child(body_row, center_node);
                        if let Some((right_div, right_n)) = right_nodes {
                            tree.append_child(body_row, right_div);
                            tree.append_child(body_row, right_n);
                        }
                        if let Some((code_div, code_n)) = code_nodes {
                            tree.append_child(body_row, code_div);
                            tree.append_child(body_row, code_n);
                        }
                    },
                    (),
                );
                vec![header, body_row]
            }
            WorkspaceViewportMode::Tablet => {
                let show_right: bool = right_open_sig.get() && explorer_enabled_sig.get();
                let show_code: bool = code_open_sig.get() && explorer_enabled_sig.get();
                let body_row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexGrow(1.0)
                    MinHeight(Length::Px(0.0))
                    FlexDirection::Row
                };
                let st_key_d: AgentClientState = st_shell.clone();
                let on_key_d = move |ui_event: &UiEvent| {
                    if let UiEventKind::KeyDown(KeyCode::Character('k' | 'K'), mods) =
                        ui_event.get_kind()
                        && (mods.get_meta() || mods.get_ctrl())
                        && st_key_d.is_plugin_enabled(PLUGIN_ID_BUILTIN_COMMAND_PALETTE)
                    {
                        st_key_d.toggle_overlay(OverlayLayer::CommandPalette);
                    }
                };
                let body_row: NodeId = view! {
                    row {
                        style: body_row_style
                        on_key: on_key_d
                    }
                };
                let center_node: NodeId =
                    mount_center_stage(&st_shell, live_tok, vp_mode, vp.get_height());
                let tree_w: f32 = if show_code {
                    190.0
                } else {
                    RIGHT_TREE_WIDTH_TABLET_PX
                };
                let right_nodes: Option<(NodeId, NodeId)> = if show_right {
                    let right_wrap_style: Style = style! {
                        Width(Length::Px(tree_w))
                        Height(Length::Percent(100.0))
                        FlexShrink(0.0)
                    };
                    let inner: NodeId = mount_code_tree_pane(&st_shell, live_tok);
                    let wrap: NodeId = view! {
                        column {
                            style: right_wrap_style
                            { inner }
                        }
                    };
                    let divider: NodeId = EuvDivider::vertical(live_tok).mount();
                    Some((divider, wrap))
                } else {
                    None
                };
                let code_nodes: Option<(NodeId, NodeId)> = if show_code {
                    let code_wrap_style: Style = style! {
                        FlexGrow(1.1)
                        FlexShrink(1.0)
                        MinWidth(Length::Px(0.0))
                        Height(Length::Percent(100.0))
                        FlexDirection::Column
                        Overflow::Hidden
                    };
                    let editor: NodeId = mount_code_editor_surface(&st_shell, live_tok, false);
                    let wrap: NodeId = view! {
                        column {
                            style: code_wrap_style
                            { editor }
                        }
                    };
                    let divider: NodeId = EuvDivider::vertical(live_tok).mount();
                    Some((divider, wrap))
                } else {
                    None
                };
                let ctx: Context = current_context();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.append_child(body_row, center_node);
                        if let Some((right_div, right_n)) = right_nodes {
                            tree.append_child(body_row, right_div);
                            tree.append_child(body_row, right_n);
                        }
                        if let Some((code_div, code_n)) = code_nodes {
                            tree.append_child(body_row, code_div);
                            tree.append_child(body_row, code_n);
                        }
                    },
                    (),
                );
                vec![header, body_row]
            }
            WorkspaceViewportMode::Mobile => {
                let vp_h: f32 = vp.get_height();
                let st_m: AgentClientState = st_shell.clone();
                let active_vid_m: Signal<String> = st_shell.get_active_plugin_view_id();
                let build_mobile_body = move || -> Vec<NodeId> {
                    let cur_tok: ThemeTokens = live_tokens_untracked(live_tok);
                    let child: NodeId = match mobile_pane_sig.get() {
                        MobileWorkspacePane::History => mount_history_pane(&st_m, cur_tok),
                        MobileWorkspacePane::Chat | MobileWorkspacePane::Tools => {
                            let vid: String = active_vid_m.get();
                            mount_plugin_view(&vid, &st_m, cur_tok, true, vp_h)
                        }
                    };
                    vec![child]
                };
                let mobile_body_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexGrow(1.0)
                    MinHeight(Length::Px(0.0))
                    FlexDirection::Column
                };
                let mobile_body: NodeId = view! {
                    column {
                        style: mobile_body_style
                        bind_children: build_mobile_body
                    }
                };
                vec![header, mobile_body]
            }
        }
    };
    let workspace_col_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
    };
    let workspace_shell: NodeId = view! {
        column {
            style: workspace_col_style
            bind_children: build_responsive_workspace
        }
    };
    let settings_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_settings_modal_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let body: NodeId = mount_settings_modal_body(st, tok);
            mount_compact_config_modal(
                st,
                OverlayLayer::SettingsModal,
                SHELL_MODAL_SETTINGS_TITLE,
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
        mount_mobile_files_drawer,
    );
    let code_modal_slot: NodeId =
        mount_lazy_overlay_slot(state, state.get_code_modal_open(), mount_code_viewer_modal);
    let models_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_models_modal_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let body: NodeId = mount_models_modal_body(st, tok);
            mount_compact_config_modal(
                st,
                OverlayLayer::ModelsModal,
                MOD_MODAL_TITLE,
                SHELL_OVERLAY_MODELS,
                body,
                tok,
            )
        },
    );
    let palette_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_command_palette_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let body: NodeId = mount_command_palette_body(st, tok);
            mount_compact_config_modal(
                st,
                OverlayLayer::CommandPalette,
                PAL_MODAL_TITLE,
                SHELL_OVERLAY_PALETTE,
                body,
                tok,
            )
        },
    );
    let root_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
    };
    let root_node: NodeId = view! {
        column {
            style: root_style
            { workspace_shell }
            { settings_slot }
            { tablet_history_slot }
            { mobile_files_slot }
            { code_modal_slot }
            { models_slot }
            { palette_slot }
        }
    };
    attach_live_theme_remap(state, root_node, tokens);
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root_node, global_scope);
        },
        (),
    );
    root_node
}
