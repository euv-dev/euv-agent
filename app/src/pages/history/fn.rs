use super::*;

/// Mounts the left Codex-style sidebar with `+ New thread`, clean workspace navigation rows, scrollable conversation threads, and minimal footer.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted left conversation history sidebar column handle.
#[must_use]
pub fn mount_history_pane(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let st_new: AgentClientState = state.clone();
    let on_new = move |_: &UiEvent| {
        let _: String = st_new.create_new_thread();
    };
    let new_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Plus,
        HIST_BTN_NEW,
        SHELL_ICON_BTN_SM_PX,
        tokens,
        on_new,
    );
    let ws_name: String = state.workspace_folder_name();
    let brand_style: Style = style! {
        FontSize(geo.get_font_body())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
        Overflow::Hidden
        TextOverflow::Ellipsis
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
    };
    let top_header_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
        Padding(Edges::new(SPACE_SM, SPACE_SM, SPACE_SM, SPACE_SM))
        FlexShrink(0.0)
    };
    let top_header: NodeId = view! {
        row {
            style: top_header_style
            text {
                style: brand_style
                { ws_name }
            }
            { new_btn }
        }
    };
    let sec_label_style: Style = style! {
        FontSize(10.0)
        FontWeight::SemiBold
        TextColor(pal.get_muted_foreground())
        Padding(Edges::new(SPACE_XS, SPACE_SM, 2.0, SPACE_SM))
    };
    let active_vid_sig: Signal<String> = state.get_active_plugin_view_id();
    let snaps_nav_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let st_nav: AgentClientState = state.clone();
    let build_nav_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let active_vid: String = active_vid_sig.get();
        let snaps: Vec<PluginStatusSnapshot> = snaps_nav_sig.get();
        let mut nav_views: Vec<PluginViewSpec> = Vec::new();
        for snap in snaps.iter() {
            if !snap.get_enabled() {
                continue;
            }
            for view_spec in snap.get_manifest().get_views().iter() {
                if view_spec.get_show_in_sidebar() {
                    nav_views.push(view_spec.clone());
                }
            }
        }
        nav_views.sort_by(|a: &PluginViewSpec, b: &PluginViewSpec| {
            a.get_order()
                .cmp(&b.get_order())
                .then_with(|| a.get_id().cmp(b.get_id()))
        });
        let mut nodes: Vec<NodeId> = Vec::with_capacity(nav_views.len());
        for view_spec in nav_views.into_iter() {
            let target_vid: String = view_spec.get_id().clone();
            let glyph: AppIconGlyph = app_icon_glyph_for_key(view_spec.get_icon());
            let label_text: String = view_spec.get_title().clone();
            let is_active: bool = active_vid == target_vid;
            let row_bg: Color = if is_active {
                lp.get_accent()
            } else {
                COLOR_TRANSPARENT
            };
            let txt_weight: FontWeight = if is_active {
                FontWeight::Medium
            } else {
                FontWeight::Normal
            };
            let base_fg: Color = if is_active {
                lp.get_foreground()
            } else {
                lp.get_muted_foreground()
            };
            let row_style: Style = style! {
                Width(Length::Percent(100.0))
                Height(Length::Px(30.0))
                FlexDirection::Row
                AlignItems::Center
                Gap(SPACE_SM)
                Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
                Radius(lg.get_radius_sm())
                Background(row_bg)
                CursorIcon::Pointer
            };
            let icon_style: Style = style! {
                Width(Length::Px(15.0))
                Height(Length::Px(15.0))
                FlexShrink(0.0)
            };
            let paint_nav_icon = move |bounds: Rect, dl: &mut DisplayList| {
                let cur_tok: ThemeTokens = live_tokens_untracked(live_tok);
                let fg: Color = remap_theme_color(base_fg, live_tok, cur_tok);
                draw_app_icon_glyph(glyph, bounds, dl, fg);
            };
            let txt_style: Style = style! {
                FontSize(13.0)
                txt_weight
                TextColor(base_fg)
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let st_click: AgentClientState = st_nav.clone();
            let on_click = move |_: &UiEvent| {
                st_click.select_plugin_view(&target_vid);
                st_click.close_overlay(OverlayLayer::TabletHistoryDrawer);
            };
            let item: NodeId = view! {
                row {
                    style: row_style
                    on_click: on_click
                    canvas {
                        style: icon_style
                        painter: paint_nav_icon
                    }
                    text {
                        style: txt_style
                        { label_text }
                    }
                }
            };
            let nav_hover: PaintStyle = style! {
                Background(lp.get_accent())
                Radius(lg.get_radius_sm())
            }
            .get_paint();
            let nav_ctx: Context = current_context();
            nav_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(item) {
                        let _: &mut SceneNode = node.set_hover_style(Some(nav_hover));
                    }
                },
                (),
            );
            nodes.push(item);
        }
        nodes
    };
    let nav_list_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(2.0)
        Padding(Edges::new(0.0, 6.0, SPACE_XS, 6.0))
        FlexShrink(0.0)
    };
    let nav_rows_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(2.0)
    };
    let nav_section: NodeId = view! {
        column {
            style: nav_list_style
            text {
                style: sec_label_style
                { HIST_SEC_WORKSPACE }
            }
            column {
                style: nav_rows_host_style
                bind_children: build_nav_rows
            }
        }
    };
    let mid_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let threads_heading_style: Style = style! {
        FontSize(10.0)
        FontWeight::SemiBold
        TextColor(pal.get_muted_foreground())
        Padding(Edges::new(SPACE_XS, SPACE_SM, 2.0, SPACE_SM))
        FlexShrink(0.0)
    };
    let threads_heading: NodeId = view! {
        text {
            style: threads_heading_style
            { HIST_SEC_THREADS }
        }
    };
    let threads_sig: Signal<Vec<AgentConversationThread>> = state.get_threads();
    let active_id_sig: Signal<String> = state.get_active_thread_id();
    let st_list: AgentClientState = state.clone();
    let build_thread_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let threads: Vec<AgentConversationThread> = threads_sig.get();
        let active_id: String = active_id_sig.get();
        if threads.is_empty() {
            let empty_style: Style = style! {
                FontSize(12.0)
                TextColor(lp.get_muted_foreground())
                Padding(Edges::all(SPACE_SM))
            };
            let empty_node: NodeId = view! {
                text {
                    style: empty_style
                    { HIST_EMPTY_LABEL }
                }
            };
            return vec![empty_node];
        }
        let mut rows: Vec<NodeId> = Vec::with_capacity(threads.len());
        for entry in threads.iter() {
            let is_active: bool = entry.get_id().as_str() == active_id.as_str();
            let thread_id: String = entry.get_id().clone();
            let st_sel: AgentClientState = st_list.clone();
            let on_select = move |_: &UiEvent| {
                st_sel.select_thread(&thread_id);
            };
            let row_bg: Color = if is_active {
                lp.get_accent()
            } else {
                COLOR_TRANSPARENT
            };
            let title_weight: FontWeight = if is_active {
                FontWeight::Medium
            } else {
                FontWeight::Normal
            };
            let row_title_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(13.0)
                title_weight
                TextColor(lp.get_foreground())
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let row_meta_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(11.0)
                TextColor(lp.get_muted_foreground())
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let item_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(2.0)
                Padding(Edges::new(6.0, SPACE_SM, 6.0, SPACE_SM))
                Radius(lg.get_radius_sm())
                Background(row_bg)
                Overflow::Hidden
                CursorIcon::Pointer
            };
            let meta_line: String = format!(
                "{} {HIST_MSG_SUFFIX} · {}",
                entry.get_messages().len(),
                entry.get_updated_at()
            );
            let title_text: String = entry.get_title().clone();
            let item_node: NodeId = view! {
                column {
                    style: item_style
                    on_click: on_select
                    text {
                        style: row_title_style
                        { title_text }
                    }
                    text {
                        style: row_meta_style
                        { meta_line }
                    }
                }
            };
            let row_hover: PaintStyle = style! {
                Background(lp.get_accent())
                Radius(lg.get_radius_sm())
            }
            .get_paint();
            let row_ctx: Context = current_context();
            row_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(item_node) {
                        let _: &mut SceneNode = node.set_hover_style(Some(row_hover));
                    }
                },
                (),
            );
            rows.push(item_node);
        }
        rows
    };
    let list_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(2.0)
        Padding(Edges::new(2.0, 6.0, SPACE_SM, 6.0))
        FlexShrink(0.0)
    };
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Overflow::Scroll
    };
    let thread_scroll: NodeId = view! {
        scroll {
            style: scroll_style
            column {
                style: list_col_style
                bind_children: build_thread_rows
            }
        }
    };
    let footer_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let st_models: AgentClientState = state.clone();
    let on_models = move |_: &UiEvent| {
        st_models.close_overlay(OverlayLayer::TabletHistoryDrawer);
        st_models.push_overlay(OverlayLayer::ModelsModal);
    };
    let models_btn: NodeId = view! {
        EuvButton {
            label: HIST_BTN_MODELS.to_string()
            tokens: tokens
            ghost()
            small()
            on_click: on_models
        }
    };
    let st_settings: AgentClientState = state.clone();
    let on_settings = move |_: &UiEvent| {
        st_settings.close_overlay(OverlayLayer::TabletHistoryDrawer);
        st_settings.push_overlay(OverlayLayer::SettingsModal);
    };
    let settings_btn: NodeId = view! {
        EuvButton {
            label: HIST_BTN_SETTINGS.to_string()
            tokens: tokens
            ghost()
            small()
            on_click: on_settings
        }
    };
    let footer_row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
        Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM))
        FlexShrink(0.0)
    };
    let utility_footer: NodeId = view! {
        row {
            style: footer_row_style
            { models_btn }
            { settings_btn }
        }
    };
    let pane_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_card())
    };
    view! {
        column {
            style: pane_style
            { top_header }
            { nav_section }
            { mid_divider }
            { threads_heading }
            { thread_scroll }
            { footer_divider }
            { utility_footer }
        }
    }
}
