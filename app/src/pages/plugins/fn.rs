use super::*;

/// Mounts the Plugins Manager center view displaying mandatory locked core plugins, live-toggleable optional plugins, and 1-click dynamic import.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Plugins Manager panel handle.
#[must_use]
pub fn mount_plugins_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = live_tok.get_palette();
    let geo: ThemeGeometry = live_tok.get_geometry();
    let title_style: Style = style! {
        FontSize(geo.get_font_title())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let sub_style: Style = style! {
        FontSize((geo.get_font_body() - 2.0).max(11.0))
        TextColor(pal.get_muted_foreground())
    };
    let st_sample: AgentClientState = state.clone();
    let on_sample = move |_: &UiEvent| {
        let _: Result<DynamicImportOutcome, PluginActionError> =
            st_sample.import_sample_plugin(SamplePluginKind::Command, true);
    };
    let sample_btn: NodeId = view! {
        EuvButton {
            label: PLG_BTN_SAMPLE_CMD.to_string()
            tokens: live_tok
            small()
            on_click: on_sample
        }
    };
    let hdr_left_style: Style = style! {
        FlexDirection::Column
        Gap(2.0)
        FlexGrow(1.0)
        MinWidth(Length::Px(0.0))
    };
    let hdr_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
    };
    let header_row: NodeId = view! {
        row {
            style: hdr_row_style
            column {
                style: hdr_left_style
                text {
                    style: title_style
                    { PLG_PAGE_TITLE }
                }
                text {
                    style: sub_style
                    { PLG_PAGE_SUBTITLE }
                }
            }
            { sample_btn }
        }
    };
    let notice_sig: Signal<String> = state.get_plugin_status_notice();
    let build_notice = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let msg: String = notice_sig.get();
        if msg.trim().is_empty() {
            return Vec::new();
        }
        let alert: NodeId = view! {
            EuvAlert {
                title: PLG_PAGE_TITLE.to_string()
                description: msg
                tone: EuvTone::Primary
                tokens: cur_tok
            }
        };
        vec![alert]
    };
    let snaps_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let st_cards: AgentClientState = state.clone();
    let build_cards = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let cp: ThemePalette = cur_tok.get_palette();
        let cg: ThemeGeometry = cur_tok.get_geometry();
        let list: Vec<PluginStatusSnapshot> = snaps_sig.get();
        let mut nodes: Vec<NodeId> = Vec::with_capacity(list.len());
        for snap in list.into_iter() {
            let m: &PluginManifest = snap.get_manifest();
            let pid: String = m.get_id().clone();
            let is_locked: bool = snap.get_locked();
            let is_enabled: bool = snap.get_enabled();
            let badge_label: String = if is_locked {
                PLG_BADGE_CORE_LOCKED.to_string()
            } else if m.is_external() {
                PLG_BADGE_IMPORTED.to_string()
            } else {
                PLG_BADGE_OPTIONAL.to_string()
            };
            let badge_tone: EuvTone = if is_locked {
                EuvTone::Primary
            } else if is_enabled {
                EuvTone::Success
            } else {
                EuvTone::Neutral
            };
            let badge: NodeId = view! {
                EuvBadge {
                    label: badge_label
                    tone: badge_tone
                    tokens: cur_tok
                }
            };
            let mut action_row: EuvActionRow = EuvActionRow::new();
            if !is_locked {
                let st_tog: AgentClientState = st_cards.clone();
                let tog_pid: String = pid.clone();
                let next_on: bool = !is_enabled;
                let on_toggle = move |_: &UiEvent| {
                    let _: Result<(), PluginActionError> = st_tog.toggle_plugin(&tog_pid, next_on);
                };
                let lbl: String = if is_enabled {
                    PLG_BTN_DISABLE.to_string()
                } else {
                    PLG_BTN_ENABLE.to_string()
                };
                let tog_btn: NodeId = view! {
                    EuvButton {
                        label: lbl
                        tokens: cur_tok
                        outline()
                        small()
                        on_click: on_toggle
                    }
                };
                action_row = action_row.child(tog_btn);
            }
            if snap.get_can_reload() {
                let st_rel: AgentClientState = st_cards.clone();
                let rel_pid: String = pid.clone();
                let on_rel = move |_: &UiEvent| {
                    let _: Result<PluginManifest, PluginActionError> =
                        st_rel.reload_plugin(&rel_pid);
                };
                let rel_btn: NodeId = view! {
                    EuvButton {
                        label: PLG_BTN_RELOAD.to_string()
                        tokens: cur_tok
                        outline()
                        small()
                        on_click: on_rel
                    }
                };
                action_row = action_row.child(rel_btn);
            }
            if snap.get_can_uninstall() {
                let st_rm: AgentClientState = st_cards.clone();
                let rm_pid: String = pid.clone();
                let on_rm = move |_: &UiEvent| {
                    let _: Result<(), PluginActionError> = st_rm.uninstall_plugin(&rm_pid);
                };
                let rm_btn: NodeId = view! {
                    EuvButton {
                        label: PLG_BTN_REMOVE.to_string()
                        tokens: cur_tok
                        destructive()
                        small()
                        on_click: on_rm
                    }
                };
                action_row = action_row.child(rm_btn);
            }
            let actions_node: NodeId = action_row.mount();
            let card_title: String = format!("{} v{}", m.get_name(), m.get_version());
            let card_desc: String = m.get_description().clone();
            let card_title_style: Style = style! {
                FontSize(cg.get_font_body())
                FontWeight::SemiBold
                TextColor(cp.get_foreground())
            };
            let card_desc_style: Style = style! {
                FontSize((cg.get_font_body() - 2.0).max(11.0))
                TextColor(cp.get_muted_foreground())
            };
            let card_top_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                AlignItems::Center
                JustifyContent::SpaceBetween
                Gap(SPACE_SM)
            };
            let card_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_XS)
                Padding(Edges::all(SPACE_SM))
                Background(cp.get_card())
                Border::new(cg.get_border_width(), cp.get_border())
                Radius(cg.get_radius_md())
            };
            let card: NodeId = view! {
                column {
                    style: card_style
                    row {
                        style: card_top_style
                        text {
                            style: card_title_style
                            { card_title }
                        }
                        { badge }
                    }
                    text {
                        style: card_desc_style
                        { card_desc }
                    }
                    { actions_node }
                }
            };
            nodes.push(card);
        }
        nodes
    };
    let list_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let notice_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
    };
    let inner_col_style: Style = style! {
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(960.0))
        FlexDirection::Column
        Gap(SPACE_MD)
        Padding(Edges::all(SPACE_MD))
    };
    let divider: NodeId = EuvDivider::horizontal(live_tok).mount();
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        Overflow::Scroll
    };
    let outer_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        AlignItems::Center
        Background(pal.get_background())
    };
    view! {
        column {
            style: outer_style
            scroll {
                style: scroll_style
                column {
                    style: inner_col_style
                    { header_row }
                    { divider }
                    column {
                        style: notice_host_style
                        bind_children: build_notice
                    }
                    column {
                        style: list_col_style
                        bind_children: build_cards
                    }
                }
            }
        }
    }
}
