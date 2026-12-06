use super::*;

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
#[must_use]
pub fn mount_progressive_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let active_tab: Signal<usize> = Signal::new(0);
    let tab_seg: NodeId = view! {
        EuvSegmented {
            options: vec![PROG_TAB_SKILLS.to_string(), PROG_TAB_MCP.to_string()]
            selected: active_tab
            tokens: tokens
        }
    };
    let st_rescan: AgentClientState = state.clone();
    let on_rescan = move |_: &UiEvent| {
        st_rescan.rescan_progressive_rules();
    };
    let rescan_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Refresh,
        PROG_BTN_RESCAN,
        SHELL_ICON_BTN_SIZE_PX,
        tokens,
        on_rescan,
    );
    let readonly_badge: NodeId = view! {
        EuvBadge {
            label: PROG_BADGE_READONLY.to_string()
            tone: EuvTone::Neutral
            tokens: tokens
        }
    };
    let title_style: Style = style! {
        FontSize(geo.get_font_body())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let left_hdr_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_SM)
    };
    let seg_wrap_style: Style = style! {
        Width(Length::Px(156.0))
        FlexShrink(0.0)
    };
    let seg_wrap: NodeId = view! {
        row {
            style: seg_wrap_style
            { tab_seg }
        }
    };
    let right_hdr_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        FlexShrink(0.0)
    };
    let header_bar_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Background(pal.get_background())
        FlexShrink(0.0)
    };
    let header_bar: NodeId = view! {
        row {
            style: header_bar_style
            row {
                style: left_hdr_style
                text {
                    style: title_style
                    { PROG_PAGE_TITLE }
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
    let header_div: NodeId = EuvDivider::horizontal(tokens).mount();
    let prog_sig: Signal<ProgressiveContextState> = state.get_progressive_state();
    let expanded_skills: Signal<BTreeSet<String>> = Signal::new(BTreeSet::new());
    let st_view: AgentClientState = state.clone();
    let build_tab_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let prog: ProgressiveContextState = prog_sig.get();
        let expanded_set: BTreeSet<String> = expanded_skills.get();
        let tab_idx: usize = active_tab.get();
        if tab_idx == 1 {
            if prog.get_mcp_servers().is_empty() {
                let empty: NodeId = view! {
                    EuvEmpty {
                        title: PROG_MCP_EMPTY_TITLE.to_string()
                        description: PROG_MCP_EMPTY_DESC.to_string()
                        tokens: live_tok
                    }
                };
                return vec![empty];
            }
            let mut nodes: Vec<NodeId> = Vec::with_capacity(prog.get_mcp_servers().len());
            for srv in prog.get_mcp_servers().iter() {
                let scope_text: &str = match srv.get_scope() {
                    RuleScope::GlobalUser => PROG_SCOPE_USER,
                    _ => PROG_SCOPE_WORKSPACE,
                };
                let target_line: String = if srv.get_args().is_empty() {
                    srv.get_command_or_url().clone()
                } else {
                    format!("{} {}", srv.get_command_or_url(), srv.get_args().join(" "))
                };
                let meta_line: String = if srv.get_env_keys().is_empty() {
                    srv.get_source_path().clone()
                } else {
                    format!(
                        "env: {} · {}",
                        srv.get_env_keys().join(", "),
                        srv.get_source_path()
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
                    Width(Length::Percent(100.0))
                    FlexDirection::Column
                    Gap(4.0)
                    Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
                    Background(lp.get_card())
                    Border::new(lg.get_border_width(), lp.get_border())
                    Radius(lg.get_radius_md())
                    CursorIcon::Pointer
                };
                let top_row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexDirection::Row
                    FlexWrap::Wrap
                    AlignItems::Center
                    JustifyContent::SpaceBetween
                    Gap(SPACE_XS)
                };
                let badge_row_style: Style = style! {
                    FlexDirection::Row
                    AlignItems::Center
                    Gap(SPACE_XS)
                };
                let name_style: Style = style! {
                    FontSize(13.0)
                    FontWeight::SemiBold
                    TextColor(lp.get_foreground())
                };
                let target_style: Style = style! {
                    FontSize(12.0)
                    TextColor(lp.get_foreground())
                    Overflow::Hidden
                    TextOverflow::Ellipsis
                };
                let meta_style: Style = style! {
                    FontSize(11.0)
                    TextColor(lp.get_muted_foreground())
                    Overflow::Hidden
                    TextOverflow::Ellipsis
                };
                let src_path: String = srv.get_source_path().clone();
                let srv_name: String = srv.get_name().clone();
                let st_click: AgentClientState = st_view.clone();
                let on_open_cfg = move |_: &UiEvent| {
                    st_click.open_local_file_preview(&src_path, &srv_name);
                };
                let top_row: NodeId = if srv.get_disabled() {
                    let dis_badge: NodeId = view! {
                        EuvBadge {
                            label: PROG_BADGE_DISABLED.to_string()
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
                nodes.push(item);
            }
            return nodes;
        }
        if prog.get_discovered().is_empty() {
            let empty: NodeId = view! {
                EuvEmpty {
                    title: PROG_EMPTY_TITLE.to_string()
                    description: PROG_EMPTY_DESC.to_string()
                    tokens: live_tok
                }
            };
            return vec![empty];
        }
        let mut nodes: Vec<NodeId> = Vec::with_capacity(prog.get_discovered().len());
        for meta in prog.get_discovered().iter() {
            let scope_text: &str = match meta.get_scope() {
                RuleScope::GlobalUser => PROG_SCOPE_USER,
                _ => PROG_SCOPE_WORKSPACE,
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
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(4.0)
                Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
                Background(lp.get_card())
                Border::new(lg.get_border_width(), lp.get_border())
                Radius(lg.get_radius_md())
                CursorIcon::Pointer
            };
            let top_row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                FlexWrap::Wrap
                AlignItems::Center
                JustifyContent::SpaceBetween
                Gap(SPACE_XS)
            };
            let badge_row_style: Style = style! {
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_XS)
            };
            let name_style: Style = style! {
                FontSize(13.0)
                FontWeight::SemiBold
                TextColor(lp.get_foreground())
            };
            let desc_style: Style = style! {
                FontSize(12.0)
                TextColor(lp.get_muted_foreground())
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let path_style: Style = style! {
                FontSize(11.0)
                TextColor(lp.get_muted_foreground())
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let entry_path: String = meta.get_entry_path().clone();
            let skill_name: String = meta.get_name().clone();
            let st_click_title: AgentClientState = st_view.clone();
            let entry_title: String = entry_path.clone();
            let name_title: String = skill_name.clone();
            let on_open_skill = move |_: &UiEvent| {
                st_click_title.open_local_file_preview(&entry_title, &name_title);
            };
            let st_click_body: AgentClientState = st_view.clone();
            let on_open_skill_body = move |_: &UiEvent| {
                st_click_body.open_local_file_preview(&entry_path, &skill_name);
            };
            let sub_files: Vec<String> = meta.get_resource_paths().clone();
            let sub_count: usize = sub_files.len();
            let is_expanded: bool = expanded_set.contains(meta.get_id());
            let mut card_children: Vec<NodeId> = Vec::new();
            let title_click_style: Style = style! {
                FlexGrow(1.0)
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
                FlexDirection::Row
                AlignItems::Center
                CursorIcon::Pointer
            };
            let top_row: NodeId = if sub_count > 0 {
                let toggle_id: String = meta.get_id().clone();
                let exp_sig: Signal<BTreeSet<String>> = expanded_skills;
                let on_toggle_files = move |_: &UiEvent| {
                    let mut next: BTreeSet<String> = exp_sig.get_untracked();
                    if !next.remove(&toggle_id) {
                        let _: bool = next.insert(toggle_id.clone());
                    }
                    let _: bool = exp_sig.set(next);
                };
                let files_label: String = if is_expanded {
                    format!("v {sub_count} files")
                } else {
                    format!("> {sub_count} files")
                };
                let files_btn: NodeId = view! {
                    EuvButton {
                        label: files_label
                        tokens: live_tok
                        outline()
                        small()
                        on_click: on_toggle_files
                    }
                };
                view! {
                    row {
                        style: top_row_style
                        row {
                            style: title_click_style
                            on_click: on_open_skill
                            text {
                                style: name_style
                                { meta.get_name().clone() }
                            }
                        }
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
                        row {
                            style: title_click_style
                            on_click: on_open_skill
                            text {
                                style: name_style
                                { meta.get_name().clone() }
                            }
                        }
                        row {
                            style: badge_row_style
                            { vendor_badge }
                            { scope_badge }
                        }
                    }
                }
            };
            let body_click_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(2.0)
                CursorIcon::Pointer
            };
            let meta_body: NodeId = view! {
                column {
                    style: body_click_style
                    on_click: on_open_skill_body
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
            card_children.push(top_row);
            card_children.push(meta_body);
            if is_expanded && !sub_files.is_empty() {
                let sub_list_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexDirection::Column
                    Gap(2.0)
                    Padding(Edges::new(SPACE_XS, 0.0, 0.0, SPACE_SM))
                };
                let sub_list: NodeId = view! {
                    column {
                        style: sub_list_style
                    }
                };
                let root_dir: String = meta.get_root_dir().clone();
                let skill_prefix: String = meta.get_name().clone();
                let mut sub_rows: Vec<NodeId> = Vec::with_capacity(sub_files.len());
                for rel in sub_files.into_iter() {
                    let full_sub: String = Path::new(&root_dir)
                        .join(&rel)
                        .to_string_lossy()
                        .to_string();
                    let display_lbl: String = format!("{skill_prefix}/{rel}");
                    let st_sub: AgentClientState = st_view.clone();
                    let on_open_sub = move |_: &UiEvent| {
                        st_sub.open_local_file_preview(&full_sub, &display_lbl);
                    };
                    let sub_row_style: Style = style! {
                        Width(Length::Percent(100.0))
                        FlexDirection::Row
                        AlignItems::Center
                        Padding(Edges::new(3.0, SPACE_XS, 3.0, SPACE_XS))
                        Radius(lg.get_radius_sm())
                        Background(lp.get_background())
                        CursorIcon::Pointer
                    };
                    let sub_txt_style: Style = style! {
                        FontSize(11.5)
                        TextColor(lp.get_foreground())
                        Overflow::Hidden
                        TextOverflow::Ellipsis
                    };
                    let row_node: NodeId = view! {
                        row {
                            style: sub_row_style
                            on_click: on_open_sub
                            text {
                                style: sub_txt_style
                                { rel }
                            }
                        }
                    };
                    let sub_hover: PaintStyle = style! {
                        Background(lp.get_accent())
                        Radius(lg.get_radius_sm())
                    }
                    .get_paint();
                    let sub_row_ctx: Context = current_context();
                    sub_row_ctx.get_scene().with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(row_node) {
                                let _: &mut SceneNode = node.set_hover_style(Some(sub_hover));
                            }
                        },
                        (),
                    );
                    sub_rows.push(row_node);
                }
                let sub_ctx: Context = current_context();
                sub_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        for row_n in sub_rows.into_iter() {
                            tree.append_child(sub_list, row_n);
                        }
                    },
                    (),
                );
                card_children.push(sub_list);
            }
            let item: NodeId = view! {
                column {
                    style: card_style
                }
            };
            let item_ctx: Context = current_context();
            item_ctx.get_scene().with_write(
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
    let list_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Padding(Edges::all(SPACE_MD))
        Overflow::Scroll
    };
    let outer_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
    };
    view! {
        column {
            style: outer_style
            { header_bar }
            { header_div }
            scroll {
                style: scroll_style
                column {
                    style: list_col_style
                    bind_children: build_tab_body
                }
            }
        }
    }
}
