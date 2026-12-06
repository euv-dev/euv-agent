use super::*;

/// Mounts the left Codex-style Conversation History pane listing all threads, `+ New` launcher, and workspace footer controls.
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
    let new_btn: NodeId = view! {
        EuvButton {
            label: HIST_BTN_NEW.to_string()
            tokens: tokens
            small()
            on_click: on_new
        }
    };
    let title_style: Style = style! {
        FontSize(geo.get_font_body())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let header_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Padding(Edges::all(SPACE_SM))
        FlexShrink(0.0)
    };
    let header_row: NodeId = view! {
        row {
            style: header_style
            text {
                style: title_style
                { HIST_PANE_TITLE }
            }
            { new_btn }
        }
    };
    let top_divider: NodeId = EuvDivider::horizontal(tokens).mount();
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
                lp.get_card()
            };
            let row_border: Color = if is_active {
                lp.get_primary()
            } else {
                lp.get_border()
            };
            let row_title_style: Style = style! {
                FontSize(lg.get_font_body())
                FontWeight::Medium
                TextColor(lp.get_foreground())
            };
            let row_meta_style: Style = style! {
                FontSize(11.0)
                TextColor(lp.get_muted_foreground())
            };
            let item_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(2.0)
                Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM))
                Radius(lg.get_radius_md())
                Background(row_bg)
                Border::new(lg.get_border_width(), row_border)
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
        Gap(SPACE_XS)
        Padding(Edges::all(SPACE_SM))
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
    let models_btn: NodeId = view! {
        EuvButton {
            label: HIST_BTN_MODELS.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_models
        }
    };
    let clone_open_sig: Signal<bool> = state.get_clone_modal_open();
    let on_clone = move |_: &UiEvent| {
        let _: bool = clone_open_sig.set_if_changed(true);
    };
    let clone_btn: NodeId = view! {
        EuvButton {
            label: HIST_BTN_CLONE.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_clone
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
            on_click: on_settings
        }
    };
    let footer_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
        Padding(Edges::all(SPACE_SM))
        FlexShrink(0.0)
    };
    let footer_row: NodeId = view! {
        row {
            style: footer_style
            { models_btn }
            { clone_btn }
            { settings_btn }
        }
    };
    let pane_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
    };
    view! {
        column {
            style: pane_style
            { header_row }
            { top_divider }
            { thread_scroll }
            { bottom_divider }
            { footer_row }
        }
    }
}
