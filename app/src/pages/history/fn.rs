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
    let new_btn_style: Style = style! {
        Width(Length::Percent(100.0))
    };
    let new_btn: NodeId = view! {
        EuvButton {
            label: HIST_BTN_NEW.to_string()
            tokens: tokens
            small()
            style: Some(new_btn_style)
            on_click: on_new
        }
    };
    let ws_name: String = state.workspace_folder_name();
    let brand_style: Style = style! {
        FontSize(geo.get_font_body())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
        Overflow::Hidden
        TextOverflow::Ellipsis
    };
    let top_header_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_XS)
        Padding(Edges::new(SPACE_SM, SPACE_SM, SPACE_SM, SPACE_SM))
        FlexShrink(0.0)
    };
    let top_header: NodeId = view! {
        column {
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
    let center_sig: Signal<WorkspaceCenterView> = state.get_center_view();
    let st_nav: AgentClientState = state.clone();
    let build_nav_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let active_view: WorkspaceCenterView = center_sig.get();
        let nav_defs: [(WorkspaceCenterView, &str); 4] = [
            (WorkspaceCenterView::Chat, HIST_NAV_CHAT),
            (WorkspaceCenterView::Terminal, HIST_NAV_TERMINAL),
            (WorkspaceCenterView::Swarm, HIST_NAV_SWARM),
            (WorkspaceCenterView::Skills, HIST_NAV_RULES),
        ];
        let mut nodes: Vec<NodeId> = Vec::with_capacity(nav_defs.len());
        for (target_view, label_text) in nav_defs.into_iter() {
            let is_active: bool = active_view == target_view;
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
            let txt_color: Color = if is_active {
                lp.get_foreground()
            } else {
                lp.get_muted_foreground()
            };
            let row_style: Style = style! {
                Width(Length::Percent(100.0))
                Height(Length::Px(30.0))
                FlexDirection::Row
                AlignItems::Center
                Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
                Radius(lg.get_radius_sm())
                Background(row_bg)
                CursorIcon::Pointer
            };
            let txt_style: Style = style! {
                FontSize(13.0)
                txt_weight
                TextColor(txt_color)
                Overflow::Hidden
                TextOverflow::Ellipsis
            };
            let st_click: AgentClientState = st_nav.clone();
            let on_click = move |_: &UiEvent| {
                st_click.switch_center_view(target_view);
                let _: bool = st_click
                    .get_tablet_history_drawer_open()
                    .set_if_changed(false);
            };
            let item: NodeId = view! {
                row {
                    style: row_style
                    on_click: on_click
                    text {
                        style: txt_style
                        { label_text }
                    }
                }
            };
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
            rows.push(item_node);
        }
        rows
    };
    let list_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(2.0)
        Padding(Edges::new(2.0, 6.0, SPACE_SM, 6.0))
    };
    let scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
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
    let bottom_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let models_open_sig: Signal<bool> = state.get_models_modal_open();
    let on_models = move |_: &UiEvent| {
        let _: bool = models_open_sig.set_if_changed(true);
    };
    let footer_btn_style: Style = style! {
        FlexGrow(1.0)
    };
    let models_btn: NodeId = view! {
        EuvButton {
            label: HIST_BTN_MODELS.to_string()
            tokens: tokens
            outline()
            small()
            style: Some(footer_btn_style)
            on_click: on_models
        }
    };
    let settings_open_sig: Signal<bool> = state.get_settings_modal_open();
    let on_settings = move |_: &UiEvent| {
        let _: bool = settings_open_sig.set_if_changed(true);
    };
    let settings_btn: NodeId = view! {
        EuvButton {
            label: HIST_BTN_SETTINGS.to_string()
            tokens: tokens
            outline()
            small()
            style: Some(footer_btn_style)
            on_click: on_settings
        }
    };
    let footer_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        Padding(Edges::all(SPACE_SM))
        FlexShrink(0.0)
    };
    let footer_row: NodeId = view! {
        row {
            style: footer_style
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
            { bottom_divider }
            { footer_row }
        }
    }
}
