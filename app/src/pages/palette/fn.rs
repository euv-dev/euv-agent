use super::*;

/// Mounts the unified `Cmd+K` Command Palette body searching enabled plugin views and slash commands.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Command Palette body node handle.
#[must_use]
pub fn mount_command_palette_body(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let query_sig: Signal<String> = state.get_command_palette_query();
    let search_input: NodeId = view! {
        EuvInput {
            value: query_sig
            placeholder: PAL_INPUT_PLACEHOLDER.to_string()
            tokens: live_tok
        }
    };
    let snaps_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let st_items: AgentClientState = state.clone();
    let build_results = move || -> Vec<NodeId> {
        let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
        let cp: ThemePalette = cur_tok.get_palette();
        let cg: ThemeGeometry = cur_tok.get_geometry();
        let needle: String = query_sig.get().trim().to_ascii_lowercase();
        let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
        let mut rows: Vec<NodeId> = Vec::new();
        for snap in snaps.iter() {
            if !snap.get_enabled() {
                continue;
            }
            let m: &PluginManifest = snap.get_manifest();
            for view_spec in m.get_views().iter() {
                if !view_spec.get_show_in_sidebar() {
                    continue;
                }
                let hay: String =
                    format!("{} {}", view_spec.get_title(), m.get_name()).to_ascii_lowercase();
                if !needle.is_empty() && !hay.contains(&needle) {
                    continue;
                }
                let target_vid: String = view_spec.get_id().clone();
                let st_nav: AgentClientState = st_items.clone();
                let on_pick = move |_: &UiEvent| {
                    st_nav.select_plugin_view(&target_vid);
                    st_nav.close_overlay(OverlayLayer::CommandPalette);
                };
                let row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    Height(Length::Px(34.0))
                    FlexDirection::Row
                    AlignItems::Center
                    JustifyContent::SpaceBetween
                    Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
                    Radius(cg.get_radius_sm())
                    CursorIcon::Pointer
                };
                let title_style: Style = style! {
                    FontSize(cg.get_font_body())
                    TextColor(cp.get_foreground())
                };
                let meta_style: Style = style! {
                    FontSize((cg.get_font_body() - 2.0).max(11.0))
                    TextColor(cp.get_muted_foreground())
                };
                let row_title: String = view_spec.get_title().clone();
                let row_meta: String = m.get_name().clone();
                let item: NodeId = view! {
                    row {
                        style: row_style
                        on_click: on_pick
                        text {
                            style: title_style
                            { row_title }
                        }
                        text {
                            style: meta_style
                            { row_meta }
                        }
                    }
                };
                rows.push(item);
            }
            for cmd in m.get_commands().iter() {
                let hay: String =
                    format!("{} {}", cmd.get_trigger(), cmd.get_description()).to_ascii_lowercase();
                if !needle.is_empty() && !hay.contains(&needle) {
                    continue;
                }
                let trigger_str: String = cmd.get_trigger().clone();
                let st_cmd: AgentClientState = st_items.clone();
                let on_run = move |_: &UiEvent| {
                    st_cmd.close_overlay(OverlayLayer::CommandPalette);
                    st_cmd.submit_user_input(&trigger_str);
                };
                let row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    Height(Length::Px(34.0))
                    FlexDirection::Row
                    AlignItems::Center
                    JustifyContent::SpaceBetween
                    Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
                    Radius(cg.get_radius_sm())
                    CursorIcon::Pointer
                };
                let title_style: Style = style! {
                    FontSize(cg.get_font_body())
                    TextColor(cp.get_foreground())
                };
                let meta_style: Style = style! {
                    FontSize((cg.get_font_body() - 2.0).max(11.0))
                    TextColor(cp.get_muted_foreground())
                };
                let cmd_lbl: String = cmd.get_trigger().clone();
                let cmd_desc: String = cmd.get_description().clone();
                let item: NodeId = view! {
                    row {
                        style: row_style
                        on_click: on_run
                        text {
                            style: title_style
                            { cmd_lbl }
                        }
                        text {
                            style: meta_style
                            { cmd_desc }
                        }
                    }
                };
                rows.push(item);
            }
        }
        if rows.is_empty() {
            let empty_style: Style = style! {
                FontSize((cg.get_font_body() - 2.0).max(11.0))
                TextColor(cp.get_muted_foreground())
                Padding(Edges::all(SPACE_SM))
            };
            let empty_node: NodeId = view! {
                text {
                    style: empty_style
                    { PAL_EMPTY_RESULTS }
                }
            };
            return vec![empty_node];
        }
        rows
    };
    let list_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(2.0)
    };
    let wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    view! {
        column {
            style: wrap_style
            { search_input }
            column {
                style: list_style
                bind_children: build_results
            }
        }
    }
}
