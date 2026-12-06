use super::*;

/// Resolves the exact VS Code Light Modern or Dark Modern Explorer color palette for `mode`.
///
/// # Arguments
///
/// - `ThemeMode` - Active light or dark theme mode.
///
/// # Returns
///
/// - `VsCodeTreePalette` - Resolved 1:1 VS Code Explorer color token set.
#[must_use]
pub fn resolve_vscode_tree_palette(mode: ThemeMode) -> VsCodeTreePalette {
    match mode {
        ThemeMode::Light => VsCodeTreePalette {
            sidebar_bg: Color::hex(VSC_LIGHT_BG),
            border: Color::hex(VSC_LIGHT_BORDER),
            row_fg: Color::hex(VSC_LIGHT_FG),
            muted_fg: Color::hex(VSC_LIGHT_MUTED),
            chevron_fg: Color::hex(VSC_LIGHT_MUTED),
            hover_bg: Color::hex(VSC_LIGHT_HOVER_BG),
            active_bg: Color::hex(VSC_LIGHT_ACTIVE_BG),
            active_fg: Color::hex(VSC_ACTIVE_FG),
            active_border: Color::hex(VSC_LIGHT_ACTIVE_BORDER),
            indent_guide: Color::hex(VSC_LIGHT_GUIDE),
            folder_icon: Color::hex(VSC_LIGHT_FOLDER_ICON),
            folder_open_icon: Color::hex(VSC_LIGHT_FOLDER_OPEN_ICON),
        },
        ThemeMode::Dark => VsCodeTreePalette {
            sidebar_bg: Color::hex(VSC_DARK_BG),
            border: Color::hex(VSC_DARK_BORDER),
            row_fg: Color::hex(VSC_DARK_FG),
            muted_fg: Color::hex(VSC_DARK_MUTED),
            chevron_fg: Color::hex(VSC_DARK_CHEVRON),
            hover_bg: Color::hex(VSC_DARK_HOVER_BG),
            active_bg: Color::hex(VSC_DARK_ACTIVE_BG),
            active_fg: Color::hex(VSC_ACTIVE_FG),
            active_border: Color::hex(VSC_DARK_ACTIVE_BORDER),
            indent_guide: Color::hex(VSC_DARK_GUIDE),
            folder_icon: Color::hex(VSC_DARK_FOLDER_ICON),
            folder_open_icon: Color::hex(VSC_DARK_FOLDER_OPEN_ICON),
        },
    }
}

/// Resolves the VS Code-style language accent color for a file icon from its filename and theme mode.
///
/// # Arguments
///
/// - `&str` - File basename (e.g. `"main.rs"` or `"Cargo.toml"`).
/// - `ThemeMode` - Active light or dark theme mode.
/// - `VsCodeTreePalette` - Active Explorer palette for default neutral tint.
///
/// # Returns
///
/// - `Color` - Language-appropriate vector icon accent color.
#[must_use]
fn resolve_vscode_file_icon_color(
    filename: &str,
    mode: ThemeMode,
    vsc: VsCodeTreePalette,
) -> Color {
    let lower: String = filename.to_ascii_lowercase();
    let is_dark: bool = mode == ThemeMode::Dark;
    if lower.ends_with(VSC_EXT_RS) {
        Color::hex(if is_dark {
            VSC_ICON_RUST_DARK
        } else {
            VSC_ICON_RUST_LIGHT
        })
    } else if lower.ends_with(VSC_EXT_TOML) {
        Color::hex(if is_dark {
            VSC_ICON_TOML_DARK
        } else {
            VSC_ICON_TOML_LIGHT
        })
    } else if lower.ends_with(VSC_EXT_JSON) {
        Color::hex(if is_dark {
            VSC_ICON_JSON_DARK
        } else {
            VSC_ICON_JSON_LIGHT
        })
    } else if lower.ends_with(VSC_EXT_MD) {
        Color::hex(if is_dark {
            VSC_ICON_MD_DARK
        } else {
            VSC_ICON_MD_LIGHT
        })
    } else if lower.ends_with(VSC_EXT_TS)
        || lower.ends_with(VSC_EXT_TSX)
        || lower.ends_with(VSC_EXT_JS)
        || lower.ends_with(VSC_EXT_JSX)
    {
        Color::hex(if is_dark {
            VSC_ICON_TS_DARK
        } else {
            VSC_ICON_TS_LIGHT
        })
    } else if lower.ends_with(VSC_EXT_PY) {
        Color::hex(if is_dark {
            VSC_ICON_PY_DARK
        } else {
            VSC_ICON_PY_LIGHT
        })
    } else if lower.ends_with(VSC_EXT_YML) || lower.ends_with(VSC_EXT_YAML) {
        Color::hex(if is_dark {
            VSC_ICON_YAML_DARK
        } else {
            VSC_ICON_YAML_LIGHT
        })
    } else if lower.ends_with(VSC_EXT_SH) {
        Color::hex(if is_dark {
            VSC_ICON_SH_DARK
        } else {
            VSC_ICON_SH_LIGHT
        })
    } else {
        vsc.get_muted_fg()
    }
}

/// Draws a crisp 16x16 VS Code vector folder or language-coded file icon directly into `display_list`.
///
/// # Arguments
///
/// - `bool` - `true` for a directory icon, `false` for a file document icon.
/// - `bool` - `true` when the directory is expanded.
/// - `Rect` - Target logical 16x16 icon bounds.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke and accent color.
fn draw_vscode_tree_icon(
    is_dir: bool,
    is_expanded: bool,
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
) {
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 16.0;
    let stroke: f32 = (side * 0.085).clamp(1.1, 1.5);
    if is_dir {
        let fill_tint: Color = color.with_alpha(if is_expanded { 48 } else { 36 });
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(ox + 1.5 * u, oy + 3.0 * u, 5.5 * u, 2.4 * u),
            color: fill_tint,
            radius: CornerRadius::new(1.5 * u, 1.5 * u, 0.0, 0.0),
            border: Border::new(stroke, color),
        });
        let body_y: f32 = if is_expanded { 6.2 } else { 5.0 };
        let body_h: f32 = if is_expanded { 7.3 } else { 8.5 };
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(ox + 1.5 * u, oy + body_y * u, 13.0 * u, body_h * u),
            color: fill_tint,
            radius: CornerRadius::all(1.6 * u),
            border: Border::new(stroke, color),
        });
        if is_expanded {
            display_list.push(DrawCommand::Line {
                from: Point::new(ox + 2.2 * u, oy + 6.2 * u),
                to: Point::new(ox + 13.8 * u, oy + 6.2 * u),
                color,
                width: stroke,
            });
        }
    } else {
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(ox + 3.0 * u, oy + 1.8 * u, 10.0 * u, 12.4 * u),
            color: color.with_alpha(20),
            radius: CornerRadius::all(1.4 * u),
            border: Border::new(stroke, color),
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(ox + 9.2 * u, oy + 1.8 * u),
            to: Point::new(ox + 13.0 * u, oy + 5.6 * u),
            color,
            width: stroke,
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(ox + 5.2 * u, oy + 8.0 * u),
            to: Point::new(ox + 10.8 * u, oy + 8.0 * u),
            color,
            width: stroke,
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(ox + 5.2 * u, oy + 10.8 * u),
            to: Point::new(ox + 9.4 * u, oy + 10.8 * u),
            color,
            width: stroke,
        });
    }
}

/// Draws vertical 1px VS Code indentation guide rails inside a tree row's left indentation gutter.
///
/// # Arguments
///
/// - `usize` - Clamped nesting depth count (`>= 1`).
/// - `Rect` - Gutter canvas bounding box covering `0..depth * VSC_TREE_INDENT_STEP`.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Indent guide stroke color (`tree.indentGuidesStroke`).
fn draw_vscode_indent_guides(
    depth: usize,
    bounds: Rect,
    display_list: &mut DisplayList,
    guide_color: Color,
) {
    let top: f32 = bounds.get_y();
    let bot: f32 = top + bounds.get_height();
    for level in 0..depth {
        let guide_x: f32 = bounds.get_x() + (level as f32) * VSC_TREE_INDENT_STEP + 7.5;
        display_list.push(DrawCommand::Line {
            from: Point::new(guide_x, top),
            to: Point::new(guide_x, bot),
            color: guide_color,
            width: 1.0,
        });
    }
}

/// Mounts the 1:1 VS Code Light Modern / Dark Modern Explorer directory tree pane; clicking any file opens the wide read-only Code Viewer Modal.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted VS Code Explorer tree pane handle.
#[must_use]
pub fn mount_code_tree_pane(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let theme_sig: Memo<ThemeTokens> = state.get_theme().get_tokens();
    let tree_sig: Signal<FileTreeNode> = state.get_workspace_tree();
    let expanded_sig: Signal<BTreeSet<String>> = state.get_expanded_dirs();
    let filter_sig: Signal<String> = state.get_tree_filter_query();
    let selected_path_sig: Signal<Option<String>> = state.get_selected_file_path();
    let st_pane: AgentClientState = state.clone();
    let build_explorer_content = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = theme_sig.get();
        let mode: ThemeMode = live_tok.get_mode();
        let vsc: VsCodeTreePalette = resolve_vscode_tree_palette(mode);
        let st_refresh: AgentClientState = st_pane.clone();
        let on_refresh = move |_: &UiEvent| {
            st_refresh.refresh_workspace_tree();
        };
        let refresh_btn: NodeId = view! {
            EuvButton {
                label: EXP_BTN_REFRESH.to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_refresh
            }
        };
        let clone_open_sig: Signal<bool> = st_pane.get_clone_modal_open();
        let on_clone = move |_: &UiEvent| {
            let _: bool = clone_open_sig.set_if_changed(true);
        };
        let clone_btn: NodeId = view! {
            EuvButton {
                label: EXP_BTN_CLONE.to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_clone
            }
        };
        let top_title_style: Style = style! {
            FontSize(VSC_TREE_HEADER_FONT_SIZE)
            FontWeight::Normal
            TextColor(vsc.get_muted_fg())
        };
        let actions_style: Style = style! {
            FlexDirection::Row
            AlignItems::Center
            Gap(4.0)
            FlexShrink(0.0)
        };
        let top_bar_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(34.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            Padding(Edges::new(0.0, 8.0, 0.0, 12.0))
            Background(vsc.get_sidebar_bg())
            FlexShrink(0.0)
        };
        let top_bar: NodeId = view! {
            row {
                style: top_bar_style
                text {
                    style: top_title_style
                    { EXP_TREE_PANE_TITLE }
                }
                row {
                    style: actions_style
                    { refresh_btn }
                    { clone_btn }
                }
            }
        };
        let ws_upper: String = st_pane.workspace_folder_name().to_ascii_uppercase();
        let section_chev_style: Style = style! {
            Width(Length::Px(14.0))
            Height(Length::Px(14.0))
            FlexShrink(0.0)
        };
        let sec_chev_col: Color = vsc.get_chevron_fg();
        let paint_sec_chev = move |bounds: Rect, dl: &mut DisplayList| {
            draw_disclosure_chevron(true, bounds, dl, sec_chev_col);
        };
        let section_title_style: Style = style! {
            FontSize(VSC_TREE_HEADER_FONT_SIZE)
            FontWeight::Bold
            TextColor(vsc.get_row_fg())
            Overflow::Hidden
            TextOverflow::Ellipsis
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
        };
        let section_hdr_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(22.0))
            FlexDirection::Row
            AlignItems::Center
            Gap(4.0)
            Padding(Edges::new(0.0, 8.0, 0.0, 6.0))
            Background(vsc.get_sidebar_bg())
            Border::new(1.0, vsc.get_border())
            FlexShrink(0.0)
        };
        let section_header: NodeId = view! {
            row {
                style: section_hdr_style
                canvas {
                    style: section_chev_style
                    painter: paint_sec_chev
                }
                text {
                    style: section_title_style
                    { ws_upper }
                }
            }
        };
        let filter_input: NodeId = view! {
            EuvInput {
                value: st_pane.get_tree_filter_query()
                placeholder: EXP_TREE_FILTER_PLACEHOLDER.to_string()
                tokens: live_tok
            }
        };
        let filter_wrap_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::new(6.0, 8.0, 6.0, 8.0))
            Background(vsc.get_sidebar_bg())
            FlexShrink(0.0)
        };
        let filter_bar: NodeId = view! {
            column {
                style: filter_wrap_style
                { filter_input }
            }
        };
        let hairline_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(1.0))
            Background(vsc.get_border())
            FlexShrink(0.0)
        };
        let top_hairline: NodeId = view! {
            view {
                style: hairline_style
            }
        };
        let st_rows: AgentClientState = st_pane.clone();
        let build_tree_rows = move || -> Vec<NodeId> {
            let root_node: FileTreeNode = tree_sig.get();
            if root_node.get_name().is_empty() && root_node.get_children().is_empty() {
                let empty: NodeId = view! {
                    EuvEmpty {
                        title: MSG_EMPTY_WORKSPACE.to_string()
                        description: EXP_EMPTY_DESC.to_string()
                        tokens: live_tok
                    }
                };
                return vec![empty];
            }
            let expanded: BTreeSet<String> = expanded_sig.get();
            let query: String = filter_sig.get();
            let active_sel: Option<String> = selected_path_sig.get();
            let rows: Vec<CodeTreeVisibleRow> =
                flatten_visible_tree_rows(&root_node, &expanded, &query);
            if rows.is_empty() {
                let no_match_style: Style = style! {
                    FontSize(12.0)
                    TextColor(vsc.get_muted_fg())
                    Padding(Edges::all(SPACE_SM))
                };
                let no_match: NodeId = view! {
                    text {
                        style: no_match_style
                        { EXP_TREE_NO_MATCHES }
                    }
                };
                return vec![no_match];
            }
            let ctx: Context = current_context();
            let mut out: Vec<NodeId> = Vec::with_capacity(rows.len());
            for entry in rows.into_iter() {
                let rel_path: String = entry.get_rel_path().clone();
                let display_name: String = entry.get_display_name().clone();
                let parent_dir: String = entry.get_parent_dir().clone();
                let is_dir: bool = entry.get_is_dir();
                let is_expanded: bool = entry.get_is_expanded();
                let is_selected: bool = !is_dir && active_sel.as_deref() == Some(rel_path.as_str());
                let clamped_depth: usize = entry.get_depth().min(CODE_TREE_MAX_INDENT_DEPTH);
                let row_bg: Color = if is_selected {
                    vsc.get_active_bg()
                } else {
                    COLOR_TRANSPARENT
                };
                let fg_col: Color = if is_selected {
                    vsc.get_active_fg()
                } else {
                    vsc.get_row_fg()
                };
                let chev_col: Color = if is_selected {
                    vsc.get_active_fg()
                } else {
                    vsc.get_chevron_fg()
                };
                let icon_col: Color = if is_selected {
                    vsc.get_active_fg()
                } else if is_dir {
                    if is_expanded {
                        vsc.get_folder_open_icon()
                    } else {
                        vsc.get_folder_icon()
                    }
                } else {
                    resolve_vscode_file_icon_color(&display_name, mode, vsc)
                };
                let name_style: Style = style! {
                    FlexGrow(1.0)
                    FlexShrink(1.0)
                    MinWidth(Length::Px(0.0))
                    FontSize(VSC_TREE_FONT_SIZE)
                    FontWeight::Normal
                    LineHeight(1.35)
                    TextColor(fg_col)
                    Overflow::Hidden
                    TextOverflow::Ellipsis
                    TextSelectMode::None
                };
                let st_click: AgentClientState = st_rows.clone();
                let click_path: String = rel_path.clone();
                let on_click = move |_: &UiEvent| {
                    if is_dir {
                        st_click.toggle_tree_dir(&click_path);
                    } else {
                        st_click.open_file_preview(&click_path);
                    }
                };
                let icon_box_style: Style = style! {
                    Width(Length::Px(VSC_TREE_ICON_SIZE))
                    Height(Length::Px(VSC_TREE_ICON_SIZE))
                    FlexShrink(0.0)
                    AlignSelf::Center
                };
                let paint_item_icon = move |bounds: Rect, dl: &mut DisplayList| {
                    draw_vscode_tree_icon(is_dir, is_expanded, bounds, dl, icon_col);
                };
                let row_node: NodeId = if parent_dir.is_empty() {
                    let mut row_style: Style = style! {
                        Width(Length::Percent(100.0))
                        Height(Length::Px(VSC_TREE_ROW_HEIGHT))
                        FlexDirection::Row
                        AlignItems::Center
                        Gap(4.0)
                        Padding(Edges::new(0.0, 8.0, 0.0, VSC_TREE_BASE_PAD_LEFT))
                        Background(row_bg)
                        Overflow::Hidden
                        CursorIcon::Pointer
                        TextSelectMode::None
                    };
                    if is_selected {
                        let _: &mut PaintStyle = row_style
                            .get_mut_paint()
                            .set_border(Border::new(1.0, vsc.get_active_border()));
                    }
                    let chev_node: NodeId = if is_dir {
                        let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
                            draw_disclosure_chevron(is_expanded, bounds, dl, chev_col);
                        };
                        view! {
                            canvas {
                                style: icon_box_style
                                painter: paint_chev
                            }
                        }
                    } else {
                        let spacer_style: Style = style! {
                            Width(Length::Px(VSC_TREE_ICON_SIZE))
                            Height(Length::Px(1.0))
                            FlexShrink(0.0)
                        };
                        view! {
                            view {
                                style: spacer_style
                            }
                        }
                    };
                    let built: NodeId = if clamped_depth > 0 {
                        let guide_w: f32 = (clamped_depth as f32) * VSC_TREE_INDENT_STEP;
                        let guide_style: Style = style! {
                            Width(Length::Px(guide_w))
                            Height(Length::Px(VSC_TREE_ROW_HEIGHT))
                            FlexShrink(0.0)
                        };
                        let guide_col: Color = vsc.get_indent_guide();
                        let paint_guides = move |bounds: Rect, dl: &mut DisplayList| {
                            draw_vscode_indent_guides(clamped_depth, bounds, dl, guide_col);
                        };
                        view! {
                            row {
                                style: row_style
                                on_click: on_click
                                canvas {
                                    style: guide_style
                                    painter: paint_guides
                                }
                                { chev_node }
                                canvas {
                                    style: icon_box_style
                                    painter: paint_item_icon
                                }
                                text {
                                    style: name_style
                                    { display_name }
                                }
                            }
                        }
                    } else {
                        view! {
                            row {
                                style: row_style
                                on_click: on_click
                                { chev_node }
                                canvas {
                                    style: icon_box_style
                                    painter: paint_item_icon
                                }
                                text {
                                    style: name_style
                                    { display_name }
                                }
                            }
                        }
                    };
                    if !is_selected {
                        let mut hover_paint: PaintStyle = row_style.get_paint();
                        let _: &mut PaintStyle =
                            hover_paint.set_background(Some(vsc.get_hover_bg()));
                        ctx.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                if let Some(scene_node) = tree.get_node_mut(built) {
                                    let _: &mut SceneNode =
                                        scene_node.set_hover_style(Some(hover_paint));
                                }
                            },
                            (),
                        );
                    }
                    built
                } else {
                    let parent_col: Color = if is_selected {
                        vsc.get_active_fg()
                    } else {
                        vsc.get_muted_fg()
                    };
                    let parent_style: Style = style! {
                        Width(Length::Percent(100.0))
                        FontSize(11.0)
                        FontWeight::Normal
                        TextColor(parent_col)
                        Overflow::Hidden
                        TextOverflow::Ellipsis
                        TextSelectMode::None
                    };
                    let text_col_style: Style = style! {
                        FlexGrow(1.0)
                        FlexShrink(1.0)
                        MinWidth(Length::Px(0.0))
                        FlexDirection::Column
                        Gap(1.0)
                    };
                    let mut hit_row_style: Style = style! {
                        Width(Length::Percent(100.0))
                        FlexDirection::Row
                        AlignItems::Center
                        Gap(6.0)
                        Padding(Edges::new(4.0, 8.0, 4.0, 10.0))
                        Background(row_bg)
                        Overflow::Hidden
                        CursorIcon::Pointer
                        TextSelectMode::None
                    };
                    if is_selected {
                        let _: &mut PaintStyle = hit_row_style
                            .get_mut_paint()
                            .set_border(Border::new(1.0, vsc.get_active_border()));
                    }
                    let built: NodeId = view! {
                        row {
                            style: hit_row_style
                            on_click: on_click
                            canvas {
                                style: icon_box_style
                                painter: paint_item_icon
                            }
                            column {
                                style: text_col_style
                                text {
                                    style: name_style
                                    { display_name }
                                }
                                text {
                                    style: parent_style
                                    { parent_dir }
                                }
                            }
                        }
                    };
                    if !is_selected {
                        let mut hover_paint: PaintStyle = hit_row_style.get_paint();
                        let _: &mut PaintStyle =
                            hover_paint.set_background(Some(vsc.get_hover_bg()));
                        ctx.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                if let Some(scene_node) = tree.get_node_mut(built) {
                                    let _: &mut SceneNode =
                                        scene_node.set_hover_style(Some(hover_paint));
                                }
                            },
                            (),
                        );
                    }
                    built
                };
                out.push(row_node);
            }
            out
        };
        let tree_col_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(0.0)
            Padding(Edges::new(2.0, 0.0, 4.0, 0.0))
            Background(vsc.get_sidebar_bg())
        };
        let tree_scroll_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexGrow(1.0)
            MinHeight(Length::Px(0.0))
            Background(vsc.get_sidebar_bg())
            Overflow::Scroll
        };
        let tree_scroll: NodeId = view! {
            scroll {
                style: tree_scroll_style
                column {
                    style: tree_col_style
                    bind_children: build_tree_rows
                }
            }
        };
        let footer_hairline: NodeId = view! {
            view {
                style: hairline_style
            }
        };
        let build_footer_path = move || -> Vec<NodeId> {
            let footer_text: String = selected_path_sig
                .get()
                .filter(|s: &String| !s.is_empty())
                .unwrap_or_else(|| EXP_FOOTER_NO_FILE.to_string());
            let txt_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(11.0)
                TextColor(vsc.get_muted_fg())
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let node: NodeId = view! {
                text {
                    style: txt_style
                    { footer_text }
                }
            };
            vec![node]
        };
        let footer_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(24.0))
            FlexDirection::Row
            AlignItems::Center
            Padding(Edges::new(0.0, 8.0, 0.0, 10.0))
            Background(vsc.get_sidebar_bg())
            FlexShrink(0.0)
        };
        let footer_bar: NodeId = view! {
            row {
                style: footer_style
                bind_children: build_footer_path
            }
        };
        let inner_pane_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Percent(100.0))
            FlexDirection::Column
            Background(vsc.get_sidebar_bg())
            Overflow::Hidden
        };
        let inner_pane: NodeId = view! {
            column {
                style: inner_pane_style
                { top_bar }
                { section_header }
                { filter_bar }
                { top_hairline }
                { tree_scroll }
                { footer_hairline }
                { footer_bar }
            }
        };
        vec![inner_pane]
    };
    let pal: ThemePalette = tokens.get_palette();
    let outer_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_card())
        Overflow::Hidden
    };
    view! {
        column {
            style: outer_style
            bind_children: build_explorer_content
        }
    }
}

/// Mounts the wide read-only Code & Git Diff Viewer modal overlay triggered directly when clicking any file in Explorer (Desktop, Tablet, or Mobile Drawer).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted fixed-position read-only Code Viewer modal portal handle.
#[must_use]
pub fn mount_code_viewer_modal(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mut ctx: Context = current_context();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let open: Signal<bool> = state.get_code_modal_open();
    let init_open: bool = open.get_untracked();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let vp_sig: Signal<Size> = use_viewport_size();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_safe_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0) + SPACE_MD,
        init_safe.get_right().max(0.0) + SPACE_MD,
        init_safe.get_bottom().max(0.0) + SPACE_MD,
        init_safe.get_left().max(0.0) + SPACE_MD,
    );
    let mode_sig: Signal<CodeStageMode> = state.get_code_stage_mode();
    let st_mode_btns: AgentClientState = state.clone();
    let build_mode_buttons = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let active_mode: CodeStageMode = mode_sig.get();
        let st_preview: AgentClientState = st_mode_btns.clone();
        let on_preview = move |_: &UiEvent| {
            let _: bool = st_preview
                .get_code_stage_mode()
                .set_if_changed(CodeStageMode::Preview);
        };
        let preview_btn: NodeId = if active_mode == CodeStageMode::Preview {
            view! {
                EuvButton {
                    label: EXP_MODE_PREVIEW.to_string()
                    tokens: live_tok
                    small()
                    on_click: on_preview
                }
            }
        } else {
            view! {
                EuvButton {
                    label: EXP_MODE_PREVIEW.to_string()
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_preview
                }
            }
        };
        let st_diff: AgentClientState = st_mode_btns.clone();
        let on_diff = move |_: &UiEvent| {
            st_diff.refresh_active_file_git_diff();
            let _: bool = st_diff
                .get_code_stage_mode()
                .set_if_changed(CodeStageMode::Diff);
        };
        let diff_btn: NodeId = if active_mode == CodeStageMode::Diff {
            view! {
                EuvButton {
                    label: EXP_MODE_DIFF.to_string()
                    tokens: live_tok
                    small()
                    on_click: on_diff
                }
            }
        } else {
            view! {
                EuvButton {
                    label: EXP_MODE_DIFF.to_string()
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_diff
                }
            }
        };
        vec![preview_btn, diff_btn]
    };
    let mode_btns_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(4.0)
        FlexShrink(0.0)
    };
    let mode_seg: NodeId = view! {
        row {
            style: mode_btns_style
            bind_children: build_mode_buttons
        }
    };
    let readonly_badge: NodeId = view! {
        EuvBadge {
            label: EXP_BADGE_READ_ONLY.to_string()
            tone: EuvTone::Neutral
            tokens: init_tok
        }
    };
    let on_close = move |_: &UiEvent| {
        let _: bool = open.set_if_changed(false);
    };
    let close_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_CLOSE_MODAL.to_string()
            tokens: init_tok
            outline()
            small()
            on_click: on_close
        }
    };
    let preview_sig: Signal<Option<FilePreviewPayload>> = state.get_file_preview();
    let build_file_breadcrumb = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let label: String = match preview_sig.get() {
            Some(preview) => {
                format!("{} · {}", preview.get_rel_path(), preview.get_language())
            }
            None => EXP_EMPTY_TITLE.to_string(),
        };
        let crumb_style: Style = style! {
            FontSize(13.0)
            FontWeight::SemiBold
            TextColor(lp.get_foreground())
            Overflow::Hidden
            TextOverflow::Ellipsis
        };
        let node: NodeId = view! {
            text {
                style: crumb_style
                { label }
            }
        };
        vec![node]
    };
    let crumb_host_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FlexDirection::Row
        AlignItems::Center
        Overflow::Hidden
    };
    let file_crumb_host: NodeId = view! {
        row {
            style: crumb_host_style
            bind_children: build_file_breadcrumb
        }
    };
    let right_bar_style: Style = style! {
        FlexShrink(0.0)
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let header_bar_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Background(pal.get_card())
        FlexShrink(0.0)
        Overflow::Hidden
    };
    let header_bar: NodeId = view! {
        row {
            style: header_bar_style
            { file_crumb_host }
            row {
                style: right_bar_style
                { readonly_badge }
                { mode_seg }
                { close_btn }
            }
        }
    };
    let bar_divider: NodeId = EuvDivider::horizontal(init_tok).mount();
    let diff_sig: Signal<Option<FileDiffPayload>> = state.get_latest_diff();
    let build_stage_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let active_mode: CodeStageMode = mode_sig.get();
        let vp: Size = vp_sig.get();
        let code_max_h: f32 = (vp.get_height() * 0.84 - 120.0).max(280.0);
        let Some(preview) = preview_sig.get() else {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: EXP_EMPTY_TITLE.to_string()
                    description: EXP_EMPTY_DESC.to_string()
                    tokens: live_tok
                }
            };
            return vec![empty];
        };
        match active_mode {
            CodeStageMode::Preview => {
                let mut code_block: EuvCodeBlock =
                    EuvCodeBlock::new(preview.get_content().clone(), live_tok);
                code_block.set_language(preview.get_language().clone());
                code_block.set_filename(Some(preview.get_rel_path().clone()));
                code_block.set_show_line_numbers(true);
                code_block.set_max_height(code_max_h);
                code_block.set_size_mode(EuvCodeBlockSizeMode::Fixed);
                vec![code_block.mount()]
            }
            CodeStageMode::Diff => {
                let Some(diff) = diff_sig.get() else {
                    let empty: NodeId = view! {
                        EuvEmpty {
                            title: EXP_DIFF_EMPTY_TITLE.to_string()
                            description: EXP_DIFF_EMPTY_DESC.to_string()
                            tokens: live_tok
                        }
                    };
                    return vec![empty];
                };
                let viewer: NodeId = EuvDiffViewer::new(
                    diff.get_old_text().clone(),
                    diff.get_new_text().clone(),
                    live_tok,
                )
                .old_title(format!("{DIFF_HEADER_BEFORE} ({})", diff.get_rel_path()))
                .new_title(format!("{DIFF_HEADER_AFTER} ({})", diff.get_rel_path()))
                .mode(DiffViewMode::Unified)
                .mount();
                vec![viewer]
            }
        }
    };
    let body_scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Padding(Edges::all(SPACE_SM))
        Background(pal.get_background())
        Overflow::Scroll
    };
    let inner_body_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let body_host: NodeId = view! {
        scroll {
            style: body_scroll_style
            column {
                style: inner_body_style
                bind_children: build_stage_body
            }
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
        ZIndex(Z_INDEX_MODAL)
        if init_open { Display::Flex } else { Display::None }
    };
    let dialog_style: Style = style! {
        Width(Length::Percent(94.0))
        MaxWidth(Length::Px(EXP_CODE_MODAL_MAX_WIDTH))
        Height(Length::Percent(86.0))
        MaxHeight(Length::Percent(88.0))
        FlexDirection::Column
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Radius(geo.get_radius_xl())
        Overflow::Hidden
        geo.get_shadow_lg()
    };
    let dismiss_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        JustifyContent::Center
        AlignItems::Center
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
                    a11y_label: EXP_CODE_MODAL_A11Y.to_string()
                    { header_bar }
                    { bar_divider }
                    { body_host }
                }
            }
        }
    };
    ctx.on_click(dismiss_wrap, move |ui_event: &UiEvent| {
        if ui_event.get_target() == dismiss_wrap {
            let _: bool = open.set_if_changed(false);
        }
    });
    for key_target in [dismiss_wrap, dialog].into_iter() {
        ctx.on_key(key_target, move |ev: &UiEvent| {
            if matches!(
                ev.get_kind(),
                UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && open.get_untracked()
            {
                let _: bool = open.set_if_changed(false);
            }
        });
    }
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let (modal_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect =
            EuvOverlayStack::bind_signal(open, EXP_CODE_MODAL_OVERLAY_NAME, Z_INDEX_MODAL);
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
                        node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(backdrop, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_open: bool = open.get();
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
                        let dirty_flags: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
                        tree.mark_dirty(backdrop, dirty_flags);
                    }
                },
                (),
            );
        })
    });
    attach_live_theme_remap(state, backdrop, init_tok);
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(backdrop, modal_scope);
        },
        (),
    );
    backdrop
}

/// Mounts the safe-area-aware Mobile Files Explorer slide-over drawer containing the 1:1 VS Code directory tree; clicking any file closes the drawer and opens the wide read-only Code Viewer modal.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted safe-area slide-over drawer portal handle.
#[must_use]
pub fn mount_mobile_files_drawer(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mut ctx: Context = current_context();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let open: Signal<bool> = state.get_mobile_files_drawer_open();
    let init_open: bool = open.get_untracked();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_safe_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0),
        init_safe.get_right().max(0.0),
        init_safe.get_bottom().max(0.0),
        init_safe.get_left().max(0.0),
    );
    let on_close = move |_: &UiEvent| {
        let _: bool = open.set_if_changed(false);
    };
    let close_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_CLOSE_MODAL.to_string()
            tokens: init_tok
            outline()
            small()
            on_click: on_close
        }
    };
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
                { SHELL_DRAWER_FILES_TITLE }
            }
            { close_btn }
        }
    };
    let hdr_div: NodeId = EuvDivider::horizontal(init_tok).mount();
    let tree_body: NodeId = mount_code_tree_pane(state, init_tok);
    let body_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Overflow::Hidden
    };
    let panel_style: Style = style! {
        Width(Length::Percent(86.0))
        MaxWidth(Length::Px(340.0))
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
        JustifyContent::End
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
                    a11y_label: EXP_MOBILE_FILES_A11Y.to_string()
                    { hdr_row }
                    { hdr_div }
                    column {
                        style: body_wrap_style
                        { tree_body }
                    }
                }
            }
        }
    };
    ctx.on_click(dismiss_row, move |ui_event: &UiEvent| {
        if ui_event.get_target() == dismiss_row {
            let _: bool = open.set_if_changed(false);
        }
    });
    for key_target in [dismiss_row, panel].into_iter() {
        ctx.on_key(key_target, move |ev: &UiEvent| {
            if matches!(
                ev.get_kind(),
                UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && open.get_untracked()
            {
                let _: bool = open.set_if_changed(false);
            }
        });
    }
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let (drawer_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect =
            EuvOverlayStack::bind_signal(open, EXP_MOBILE_FILES_OVERLAY_NAME, Z_INDEX_DRAWER);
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
                        node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        let dirty_safe: u16 = DIRTY_LAYOUT + DIRTY_PAINT;
                        tree.mark_dirty(backdrop, dirty_safe);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_open: bool = open.get();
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
                        let dirty_flags: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
                        tree.mark_dirty(backdrop, dirty_flags);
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

/// Mounts the Git Clone modal form body displayed inside the single-page overlay modal.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted modal form container handle.
#[must_use]
pub fn mount_clone_modal_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let url_input: NodeId = view! {
        EuvInput {
            value: state.get_clone_url_input()
            placeholder: EXP_FIELD_URL_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let url_field: NodeId = view! {
        EuvField {
            label: EXP_FIELD_URL_LABEL.to_string()
            error: String::new()
            control: url_input
            tokens: tokens
        }
    };
    let dir_input: NodeId = view! {
        EuvInput {
            value: state.get_clone_dir_input()
            placeholder: EXP_FIELD_DIR_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let dir_field: NodeId = view! {
        EuvField {
            label: EXP_FIELD_DIR_LABEL.to_string()
            error: String::new()
            control: dir_input
            tokens: tokens
        }
    };
    let st_clone_go: AgentClientState = state.clone();
    let on_clone_confirm = move |_: &UiEvent| {
        let url: String = st_clone_go.get_clone_url_input().get_untracked();
        let dir_raw: String = st_clone_go.get_clone_dir_input().get_untracked();
        let target_dir: Option<String> = if dir_raw.trim().is_empty() {
            None
        } else {
            Some(dir_raw.trim().to_string())
        };
        st_clone_go.clone_repository(&url, target_dir);
        let _: bool = st_clone_go.get_clone_modal_open().set_if_changed(false);
    };
    let confirm_clone_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_CLONE_CONFIRM.to_string()
            tokens: tokens
            small()
            on_click: on_clone_confirm
        }
    };
    let clone_open_sig: Signal<bool> = state.get_clone_modal_open();
    let on_clone_cancel = move |_: &UiEvent| {
        let _: bool = clone_open_sig.set_if_changed(false);
    };
    let cancel_clone_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_CANCEL.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_clone_cancel
        }
    };
    let modal_actions: NodeId = EuvActionRow::new()
        .child(confirm_clone_btn)
        .child(cancel_clone_btn)
        .mount();
    let modal_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_MD)
    };
    view! {
        column {
            style: modal_col_style
            { url_field }
            { dir_field }
            { modal_actions }
        }
    }
}
