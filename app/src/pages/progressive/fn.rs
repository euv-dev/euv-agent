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
    let st_view: AgentClientState = state.clone();
    let build_tab_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let prog: ProgressiveContextState = prog_sig.get();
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
            let st_click: AgentClientState = st_view.clone();
            let on_open_skill = move |_: &UiEvent| {
                st_click.open_local_file_preview(&entry_path, &skill_name);
            };
            let item: NodeId = view! {
                column {
                    style: card_style
                    on_click: on_open_skill
                    row {
                        style: top_row_style
                        text {
                            style: name_style
                            { meta.get_name().clone() }
                        }
                        row {
                            style: badge_row_style
                            { vendor_badge }
                            { scope_badge }
                        }
                    }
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
