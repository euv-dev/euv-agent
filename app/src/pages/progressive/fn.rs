use super::*;

/// Mounts a compact pill disclosure button showing a crisp vector chevron and sub-file count with hover feedback isolated strictly to the button surface.
///
/// # Arguments
///
/// - `&str` - Skill display name used in accessibility labels.
/// - `usize` - Number of nested skill resource files.
/// - `bool` - Whether the skill resource drawer is currently expanded.
/// - `AppLocale` - Active UI locale for unit labels and accessibility text.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click event handler toggling expanded state.
///
/// # Returns
///
/// - `NodeId` - Mounted disclosure pill button handle.
#[must_use]
fn mount_skill_files_toggle_btn<F>(
    skill_name: &str,
    sub_count: usize,
    is_expanded: bool,
    locale: AppLocale,
    tokens: ThemeTokens,
    on_toggle: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let base_fg: Color = pal.get_foreground();
    let idle_bg: Color = if is_expanded {
        pal.get_accent()
    } else {
        pal.get_muted()
    };
    let unit_word: &str = if sub_count == 1 {
        t(locale, I18N_KEY_COMMON_FILE_SINGULAR)
    } else {
        t(locale, I18N_KEY_COMMON_FILE_PLURAL)
    };
    let label_text: String = format!("{sub_count} {unit_word}");
    let a11y_key: &str = if is_expanded {
        I18N_KEY_PROGRESSIVE_A11Y_COLLAPSE
    } else {
        I18N_KEY_PROGRESSIVE_A11Y_EXPAND
    };
    let a11y_text: String = t_replace(locale, a11y_key, &[(I18N_PH_NAME, skill_name)]);
    let chev_style: Style = style! {
        Width::Size(Length::Number(PROG_FILES_CHEVRON_PX))
        Height::Size(Length::Number(PROG_FILES_CHEVRON_PX))
        Interact::PointerEvents(PointerEvents::None)
        Flex::Shrink(FlexFactor::None)
    };
    let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
        let fg: Color = UiThemeState::live_tokens_untracked(tokens)
            .get_palette()
            .get_foreground();
        EuvIcon::draw_disclosure_chevron(is_expanded, bounds, dl, fg);
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(base_fg)
        Interact::PointerEvents(PointerEvents::None)
    };
    let btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(PROG_FILES_TOGGLE_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(0.0, 9.0, 0.0, 7.0))
        Paint::Background(idle_bg)
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(pal.get_accent())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
    }
    .get_paint();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_text
            on_click: on_toggle
            canvas {
                style: chev_style
                painter: paint_chev
            }
            text {
                style: lbl_style
                { label_text }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    btn
}

/// Mounts the nested expanded skill resource file drawer with a left vertical guide line, zero inter-row gaps to eliminate gap-hover flicker, and crisp single-row hover feedback.
///
/// # Arguments
///
/// - `&str` - Skill root directory path on disk.
/// - `&str` - Skill display name prefix for preview titles.
/// - `&[String]` - Relative resource file paths inside the skill directory.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted expanded resource drawer container handle.
#[must_use]
fn mount_expanded_skill_files_drawer(
    root_dir: &str,
    skill_name: &str,
    sub_files: &[String],
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let well_radius: f32 = ThemeTokens::concentric_radius(geo.get_radius_md(), 2.0);
    let row_radius: f32 = ThemeTokens::concentric_radius(well_radius, 2.0);
    let hdr_style: Style = style! {
        Text::Size(Length::Number(10.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_muted_foreground())
        Space::Padding(Edges::new(2.0, 8.0, 4.0, 8.0))
    };
    let rows_col_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(0.0))
    };
    let rows_col: NodeId = view! {
        column {
            style: rows_col_style
        }
    };
    let ctx: Context = Context::current();
    let mut row_nodes: Vec<NodeId> = Vec::with_capacity(sub_files.len());
    for rel in sub_files.iter() {
        let full_sub: String = Path::new(root_dir).join(rel).to_string_lossy().to_string();
        let display_lbl: String = format!("{skill_name}/{rel}");
        let st_sub: AgentClientState = state.clone();
        let on_open_sub = move |_: &Event| {
            st_sub.open_local_file_preview(&full_sub, &display_lbl);
        };
        let icon_style: Style = style! {
            Width::Size(Length::Number(PROG_SUB_FILE_ICON_PX))
            Height::Size(Length::Number(PROG_SUB_FILE_ICON_PX))
            Interact::PointerEvents(PointerEvents::None)
            Flex::Shrink(FlexFactor::None)
        };
        let sub_basename: &str = Path::new(rel)
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or(rel);
        let sub_raster_icon: Option<VscodeRasterIcon> =
            agent_embedded_vscode_file_raster_icon(sub_basename, tokens.get_mode(), false);
        let paint_file_icon = move |bounds: Rect, dl: &mut DisplayList| {
            if let Some(icon) = &sub_raster_icon {
                dl.push(DrawCommand::SharedImage {
                    rect: bounds,
                    opacity: 1.0,
                    width: icon.get_width(),
                    height: icon.get_height(),
                    pixels: icon.get_pixels().clone(),
                    radius: CornerRadius::all(0.0),
                });
            } else {
                let fg: Color = UiThemeState::live_tokens_untracked(tokens)
                    .get_palette()
                    .get_muted_foreground();
                draw_app_icon_glyph(AppIconGlyph::Rules, bounds, dl, fg);
            }
        };
        let sub_txt_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(12.0))
            Text::Color(pal.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Interact::PointerEvents(PointerEvents::None)
        };
        let sub_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::new(5.0, 8.0, 5.0, 8.0))
            Paint::Radius(Length::Number(row_radius))
            Paint::Background(COLOR_TRANSPARENT)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let rel_owned: String = rel.clone();
        let row_node: NodeId = view! {
            row {
                style: sub_row_style
                role: A11yRole::Button
                a11y_label: rel_owned.clone()
                on_click: on_open_sub
                canvas {
                    style: icon_style
                    painter: paint_file_icon
                }
                text {
                    style: sub_txt_style
                    { rel_owned }
                }
            }
        };
        let sub_hover: PaintStyle = style! {
            Paint::Background(pal.get_accent())
            Paint::Radius(Length::Number(row_radius))
        }
        .get_paint();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(row_node) {
                    let _: &mut SceneNode = node.set_hover_style(Some(sub_hover));
                }
            },
            (),
        );
        row_nodes.push(row_node);
    }
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for row_n in row_nodes.into_iter() {
                tree.append_child(rows_col, row_n);
            }
        },
        (),
    );
    let guide_style: Style = style! {
        Width::Size(Length::Number(PROG_GUIDE_BAR_WIDTH_PX))
        Flex::AlignSelf(AlignSelf::Stretch)
        Flex::Shrink(FlexFactor::None)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Paint::Background(pal.get_border())
    };
    let inner_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let well_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Space::Padding(Edges::new(6.0, 6.0, 6.0, 8.0))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(well_radius))
    };
    let drawer_loc: AppLocale = state.active_locale_untracked();
    let files_hdr_lbl: &str = t(drawer_loc, I18N_KEY_PROGRESSIVE_FILES_HEADER);
    view! {
        column {
            style: well_style
            text {
                style: hdr_style
                { files_hdr_lbl }
            }
            row {
                style: inner_row_style
                view {
                    style: guide_style
                }
                { rows_col }
            }
        }
    }
}

/// Mounts the strictly read-only Local Skills & MCP inspector panel verifying zero built-ins and allowing read-only document preview.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted read-only Skills & MCP inspector container handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_progressive_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        ProgressivePanel {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the progressive rules and skills panel backing [`ProgressivePanel`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active theme tokens snapshot.
///
/// # Returns
///
/// - `NodeId` - Mounted root scene node handle.
#[must_use]
pub(crate) fn render_progressive_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let tokens: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let prog_loc: AppLocale = state.active_locale_untracked();
    let active_tab: Signal<usize> = Signal::new(0);
    let tab_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                t(prog_loc, I18N_KEY_SKILLS_TAB_SKILLS).to_string(),
                t(prog_loc, I18N_KEY_SKILLS_TAB_MCP).to_string(),
            ]
            selected: active_tab
            tokens: tokens
        }
    };
    let st_rescan: AgentClientState = state.clone();
    let on_rescan = move |_: &Event| {
        st_rescan.rescan_progressive_rules();
    };
    let rescan_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        t(prog_loc, I18N_KEY_PROGRESSIVE_A11Y_RESCAN),
        SHELL_ICON_BTN_SIZE_PX,
        tokens,
        on_rescan,
    );
    let readonly_badge: NodeId = view! {
        EuvBadge {
            label: t(prog_loc, I18N_KEY_SKILLS_BADGE_READONLY).to_string()
            tone: EuvTone::Neutral
            tokens: tokens
        }
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(geo.get_font_body()))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
    };
    let left_hdr_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let seg_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
    };
    let seg_wrap: NodeId = view! {
        row {
            style: seg_wrap_style
            { tab_seg }
        }
    };
    let right_hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let header_bar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(pal.get_background())
        Flex::Shrink(FlexFactor::None)
    };
    let prog_loc: AppLocale = state.active_locale_untracked();
    let prog_title: &str = t(prog_loc, I18N_KEY_SKILLS_TITLE);
    let header_bar: NodeId = view! {
        column {
            style: header_bar_style
            row {
                style: left_hdr_style
                text {
                    style: title_style
                    { prog_title }
                }
                { readonly_badge }
            }
            row {
                style: right_hdr_style
                { seg_wrap }
                { rescan_btn }
            }
        }
    };
    let header_div: NodeId = view! {
        EuvDivider {
            tokens: tokens
        }
    };
    let prog_sig: Signal<ProgressiveContextState> = state.get_progressive_state();
    let expanded_skills: Signal<BTreeSet<String>> = Signal::new(BTreeSet::new());
    let st_view: AgentClientState = state.clone();
    let build_tab_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let prog: ProgressiveContextState = prog_sig.get();
        let expanded_set: BTreeSet<String> = expanded_skills.get();
        let tab_idx: usize = active_tab.get();
        if tab_idx == 1 {
            if prog.get_mcp_servers().is_empty() {
                let empty: NodeId = view! {
                    EuvEmpty {
                        title: t(prog_loc, I18N_KEY_SKILLS_MCP_EMPTY_TITLE).to_string()
                        description: t(prog_loc, I18N_KEY_PROGRESSIVE_MCP_EMPTY_DESC).to_string()
                        tokens: live_tok
                    }
                };
                return vec![empty];
            }
            let mut nodes: Vec<NodeId> = Vec::with_capacity(prog.get_mcp_servers().len());
            for srv in prog.get_mcp_servers().iter() {
                let scope_text: &str = match srv.get_scope() {
                    RuleScope::GlobalUser => t(prog_loc, I18N_KEY_SKILLS_SCOPE_USER),
                    _ => t(prog_loc, I18N_KEY_SKILLS_SCOPE_WORKSPACE),
                };
                let target_line: String = if srv.get_args().is_empty() {
                    srv.get_command_or_url().clone()
                } else {
                    format!("{} {}", srv.get_command_or_url(), srv.get_args().join(" "))
                };
                let meta_line: String = if srv.get_env_keys().is_empty() {
                    srv.get_source_path().clone()
                } else {
                    let env_joined: String = srv.get_env_keys().join(", ");
                    t_replace(
                        prog_loc,
                        I18N_KEY_PROGRESSIVE_ENV_PREFIX,
                        &[
                            (I18N_PH_VALUE, env_joined.as_str()),
                            (I18N_PH_DETAIL, srv.get_source_path().as_str()),
                        ],
                    )
                };
                let tr_badge: NodeId = view! {
                    EuvBadge {
                        label: srv.get_transport().clone()
                        tone: EuvTone::Primary
                        tokens: live_tok
                    }
                };
                let sc_badge: NodeId = view! {
                    EuvBadge {
                        label: scope_text.to_string()
                        tone: EuvTone::Neutral
                        tokens: live_tok
                    }
                };
                let card_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Column)
                    Space::Gap(Length::Number(4.0))
                    Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
                    Paint::Background(lp.get_card())
                    Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                    Paint::Radius(Length::Number(lg.get_radius_lg()))
                    Paint::Shadow(lg.get_shadow_sm())
                    Interact::Cursor(CursorIcon::Pointer)
                };
                let top_row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Row)
                    Flex::Wrap(FlexWrap::Wrap)
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Space::Gap(Length::Number(SPACE_XS))
                };
                let badge_row_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                    Flex::Shrink(FlexFactor::None)
                };
                let name_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(lp.get_foreground())
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Layout::Overflow(Overflow::Hidden)
                    Text::Overflow(TextOverflow::Ellipsis)
                };
                let target_style: Style = style! {
                    Text::Size(Length::Number(12.0))
                    Text::Color(lp.get_foreground())
                    Layout::Overflow(Overflow::Hidden)
                    Text::Overflow(TextOverflow::Ellipsis)
                };
                let meta_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Color(lp.get_muted_foreground())
                    Layout::Overflow(Overflow::Hidden)
                    Text::Overflow(TextOverflow::Ellipsis)
                };
                let src_path: String = srv.get_source_path().clone();
                let srv_name: String = srv.get_name().clone();
                let st_click: AgentClientState = st_view.clone();
                let on_open_cfg = move |_: &Event| {
                    st_click.open_local_file_preview(&src_path, &srv_name);
                };
                let top_row: NodeId = if srv.get_disabled() {
                    let dis_badge: NodeId = view! {
                        EuvBadge {
                            label: t(prog_loc, I18N_KEY_SKILLS_BADGE_DISABLED).to_string()
                            tone: EuvTone::Warning
                            tokens: live_tok
                        }
                    };
                    view! {
                        row {
                            style: top_row_style
                            text {
                                style: name_style
                                { srv.get_name().clone() }
                            }
                            row {
                                style: badge_row_style
                                { tr_badge }
                                { sc_badge }
                                { dis_badge }
                            }
                        }
                    }
                } else {
                    view! {
                        row {
                            style: top_row_style
                            text {
                                style: name_style
                                { srv.get_name().clone() }
                            }
                            row {
                                style: badge_row_style
                                { tr_badge }
                                { sc_badge }
                            }
                        }
                    }
                };
                let item: NodeId = view! {
                    column {
                        style: card_style
                        role: A11yRole::Button
                        a11y_label: srv.get_name().clone()
                        on_click: on_open_cfg
                        { top_row }
                        text {
                            style: target_style
                            { target_line }
                        }
                        text {
                            style: meta_style
                            { meta_line }
                        }
                    }
                };
                let mcp_hov_paint: PaintStyle = style! {
                    Paint::Background(lp.get_accent())
                    Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                    Paint::Radius(Length::Number(lg.get_radius_lg()))
                }
                .get_paint();
                let ctx_mcp: Context = Context::current();
                ctx_mcp.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(item) {
                            let _: &mut SceneNode = node.set_hover_style(Some(mcp_hov_paint));
                            let _: &mut InteractionState =
                                node.get_mut_interaction().set_focusable(true);
                        }
                    },
                    (),
                );
                nodes.push(item);
            }
            return nodes;
        }
        let skills_mgr: NodeId = view! {
            SkillsManagerSection {
                state: st_view.clone()
                tokens: live_tok
            }
        };
        if prog.get_discovered().is_empty() {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: t(prog_loc, I18N_KEY_SKILLS_EMPTY_TITLE).to_string()
                    description: t(prog_loc, I18N_KEY_PROGRESSIVE_EMPTY_DESC).to_string()
                    tokens: live_tok
                }
            };
            return vec![skills_mgr, empty];
        }
        let mut nodes: Vec<NodeId> = Vec::with_capacity(prog.get_discovered().len() + 1);
        nodes.push(skills_mgr);
        let row_ctx: Context = Context::current();
        for meta in prog.get_discovered().iter() {
            let scope_text: &str = match meta.get_scope() {
                RuleScope::GlobalUser => t(prog_loc, I18N_KEY_SKILLS_SCOPE_USER),
                _ => t(prog_loc, I18N_KEY_SKILLS_SCOPE_WORKSPACE),
            };
            let vendor_badge: NodeId = view! {
                EuvBadge {
                    label: meta.get_vendor().display_name().to_string()
                    tone: EuvTone::Primary
                    tokens: live_tok
                }
            };
            let scope_badge: NodeId = view! {
                EuvBadge {
                    label: scope_text.to_string()
                    tone: EuvTone::Neutral
                    tokens: live_tok
                }
            };
            let card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
                Paint::Background(lp.get_card())
                Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                Paint::Radius(Length::Number(lg.get_radius_lg()))
                Paint::Shadow(lg.get_shadow_sm())
            };
            let top_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let badge_row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(6.0))
                Flex::Shrink(FlexFactor::None)
            };
            let name_style: Style = style! {
                Text::Size(Length::Number(13.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Interact::PointerEvents(PointerEvents::None)
            };
            let desc_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Interact::PointerEvents(PointerEvents::None)
            };
            let path_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.0))
                Text::Color(lp.get_muted_foreground())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Interact::PointerEvents(PointerEvents::None)
            };
            let entry_path: String = meta.get_entry_path().clone();
            let skill_name: String = meta.get_name().clone();
            let st_click_entry: AgentClientState = st_view.clone();
            let entry_for_title: String = entry_path.clone();
            let name_for_title: String = skill_name.clone();
            let on_open_title = move |_: &Event| {
                st_click_entry.open_local_file_preview(&entry_for_title, &name_for_title);
            };
            let st_click_body: AgentClientState = st_view.clone();
            let on_open_body = move |_: &Event| {
                st_click_body.open_local_file_preview(&entry_path, &skill_name);
            };
            let sub_files: Vec<String> = meta.get_resource_paths().clone();
            let sub_count: usize = sub_files.len();
            let is_expanded: bool = expanded_set.contains(meta.get_id());
            let title_btn_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(140.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::new(3.0, 6.0, 3.0, 6.0))
                Paint::Radius(Length::Number(lg.get_radius_sm()))
                Paint::Background(COLOR_TRANSPARENT)
                Interact::Cursor(CursorIcon::Pointer)
            };
            let title_hover: PaintStyle = style! {
                Paint::Background(lp.get_accent())
                Paint::Radius(Length::Number(lg.get_radius_sm()))
            }
            .get_paint();
            let open_a11y: String = t_replace(
                prog_loc,
                I18N_KEY_PROGRESSIVE_A11Y_OPEN_SKILL,
                &[(I18N_PH_NAME, meta.get_name().as_str())],
            );
            let title_btn: NodeId = view! {
                row {
                    style: title_btn_style
                    role: A11yRole::Button
                    a11y_label: open_a11y
                    on_click: on_open_title
                    text {
                        style: name_style
                        { meta.get_name().clone() }
                    }
                }
            };
            row_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(title_btn) {
                        let _: &mut SceneNode = node.set_hover_style(Some(title_hover));
                    }
                },
                (),
            );
            let top_row: NodeId = if sub_count > 0 {
                let toggle_id: String = meta.get_id().clone();
                let exp_sig: Signal<BTreeSet<String>> = expanded_skills;
                let on_toggle_files = move |_: &Event| {
                    let mut next: BTreeSet<String> = exp_sig.get_untracked();
                    if !next.remove(&toggle_id) {
                        let _: bool = next.insert(toggle_id.clone());
                    }
                    let _: bool = exp_sig.set(next);
                };
                let files_btn: NodeId = mount_skill_files_toggle_btn(
                    meta.get_name(),
                    sub_count,
                    is_expanded,
                    prog_loc,
                    live_tok,
                    on_toggle_files,
                );
                view! {
                    row {
                        style: top_row_style
                        { title_btn }
                        row {
                            style: badge_row_style
                            { files_btn }
                            { vendor_badge }
                            { scope_badge }
                        }
                    }
                }
            } else {
                view! {
                    row {
                        style: top_row_style
                        { title_btn }
                        row {
                            style: badge_row_style
                            { vendor_badge }
                            { scope_badge }
                        }
                    }
                }
            };
            let body_click_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(2.0))
                Space::Padding(Edges::new(4.0, 6.0, 4.0, 6.0))
                Paint::Radius(Length::Number(lg.get_radius_md()))
                Interact::Cursor(CursorIcon::Pointer)
            };
            let meta_body: NodeId = view! {
                column {
                    style: body_click_style
                    role: A11yRole::Button
                    a11y_label: meta.get_name().clone()
                    on_click: on_open_body
                    text {
                        style: desc_style
                        { meta.get_description().clone() }
                    }
                    text {
                        style: path_style
                        { meta.get_entry_path().clone() }
                    }
                }
            };
            let body_hov_paint: PaintStyle = style! {
                Paint::Background(lp.get_accent())
                Paint::Radius(Length::Number(lg.get_radius_md()))
            }
            .get_paint();
            row_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(meta_body) {
                        let _: &mut SceneNode = node.set_hover_style(Some(body_hov_paint));
                        let _: &mut InteractionState =
                            node.get_mut_interaction().set_focusable(true);
                    }
                },
                (),
            );
            let mut card_children: Vec<NodeId> = vec![top_row, meta_body];
            if is_expanded && !sub_files.is_empty() {
                let drawer: NodeId = mount_expanded_skill_files_drawer(
                    meta.get_root_dir(),
                    meta.get_name(),
                    &sub_files,
                    &st_view,
                    live_tok,
                );
                card_children.push(drawer);
            }
            let item: NodeId = view! {
                column {
                    style: card_style
                }
            };
            row_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for child in card_children.into_iter() {
                        tree.append_child(item, child);
                    }
                },
                (),
            );
            nodes.push(item);
        }
        nodes
    };
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_list_pad: Edges = Edges::new(
        SPACE_MD,
        SPACE_MD + init_safe.get_right().max(0.0),
        SPACE_MD + init_safe.get_bottom().max(0.0),
        SPACE_MD + init_safe.get_left().max(0.0),
    );
    let list_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(init_list_pad)
        Flex::Shrink(FlexFactor::None)
    };
    let scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Scroll)
    };
    let outer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
        Layout::Overflow(Overflow::Hidden)
    };
    let mut list_col: NodeId = NodeId::default();
    let root: NodeId = view! {
        column {
            style: outer_style
            { header_bar }
            { header_div }
            scroll {
                style: scroll_style
                column {
                    node_ref: list_col
                    style: list_col_style
                    bind_children: build_tab_body
                }
            }
        }
    };
    let ctx: Context = Context::current();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = Edges::new(
                SPACE_MD,
                SPACE_MD + safe.get_right().max(0.0),
                SPACE_MD + safe.get_bottom().max(0.0),
                SPACE_MD + safe.get_left().max(0.0),
            );
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(list_col) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(list_col, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, safe_scope);
        },
        (),
    );
    root
}
