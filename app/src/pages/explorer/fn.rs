use super::*;

/// Mounts the persistent right Codex Code Explorer pane displaying clean basenames, collapsible folders, instant file search, and full-path status footer.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted right code tree pane handle.
#[must_use]
pub fn mount_code_tree_pane(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let st_refresh: AgentClientState = state.clone();
    let on_refresh = move |_: &UiEvent| {
        st_refresh.refresh_workspace_tree();
    };
    let refresh_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_REFRESH.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_refresh
        }
    };
    let clone_open_sig: Signal<bool> = state.get_clone_modal_open();
    let on_clone = move |_: &UiEvent| {
        let _: bool = clone_open_sig.set_if_changed(true);
    };
    let clone_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_CLONE.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_clone
        }
    };
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let ws_name: String = state.workspace_folder_name();
    let title_style: Style = style! {
        FontSize(geo.get_font_body())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let ws_subtitle_style: Style = style! {
        FontSize(11.0)
        TextColor(pal.get_muted_foreground())
        Overflow::Hidden
        TextOverflow::Ellipsis
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
    };
    let title_col_style: Style = style! {
        FlexDirection::Column
        FlexGrow(1.0)
        MinWidth(Length::Px(0.0))
        Gap(1.0)
    };
    let actions_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(4.0)
        FlexShrink(0.0)
    };
    let header_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
        Padding(Edges::new(SPACE_SM, SPACE_SM, SPACE_XS, SPACE_SM))
        FlexShrink(0.0)
    };
    let header_row: NodeId = view! {
        row {
            style: header_style
            column {
                style: title_col_style
                text {
                    style: title_style
                    { EXP_TREE_PANE_TITLE }
                }
                text {
                    style: ws_subtitle_style
                    { ws_name }
                }
            }
            row {
                style: actions_style
                { refresh_btn }
                { clone_btn }
            }
        }
    };
    let filter_input: NodeId = view! {
        EuvInput {
            value: state.get_tree_filter_query()
            placeholder: EXP_TREE_FILTER_PLACEHOLDER.to_string()
            tokens: tokens
        }
    };
    let filter_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        Padding(Edges::new(0.0, SPACE_SM, SPACE_XS, SPACE_SM))
        FlexShrink(0.0)
    };
    let filter_bar: NodeId = view! {
        column {
            style: filter_wrap_style
            { filter_input }
        }
    };
    let header_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let tree_sig: Signal<FileTreeNode> = state.get_workspace_tree();
    let expanded_sig: Signal<BTreeSet<String>> = state.get_expanded_dirs();
    let filter_sig: Signal<String> = state.get_tree_filter_query();
    let selected_path_sig: Signal<Option<String>> = state.get_selected_file_path();
    let st_rows: AgentClientState = state.clone();
    let build_tree_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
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
                TextColor(lp.get_muted_foreground())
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
        let row_radius: f32 = lg.get_radius_sm().min(6.0);
        let mut out: Vec<NodeId> = Vec::with_capacity(rows.len());
        for entry in rows.into_iter() {
            let rel_path: String = entry.get_rel_path().clone();
            let display_name: String = entry.get_display_name().clone();
            let parent_dir: String = entry.get_parent_dir().clone();
            let is_dir: bool = entry.get_is_dir();
            let is_expanded: bool = entry.get_is_expanded();
            let is_selected: bool = !is_dir && active_sel.as_deref() == Some(rel_path.as_str());
            let clamped_depth: usize = entry.get_depth().min(CODE_TREE_MAX_INDENT_DEPTH);
            let left_pad: f32 = 8.0 + (clamped_depth as f32) * CODE_TREE_INDENT_STEP_PX;
            let row_bg: Color = if is_selected {
                lp.get_accent()
            } else {
                COLOR_TRANSPARENT
            };
            let name_color: Color = lp.get_foreground();
            let name_weight: FontWeight = if is_dir || is_selected {
                FontWeight::Medium
            } else {
                FontWeight::Normal
            };
            let marker_text: &str = if is_dir {
                if is_expanded {
                    EXP_DIR_OPEN_MARK
                } else {
                    EXP_DIR_CLOSED_MARK
                }
            } else {
                EXP_FILE_MARK
            };
            let marker_style: Style = style! {
                Width(Length::Px(12.0))
                FlexShrink(0.0)
                FontSize(11.0)
                FontWeight::SemiBold
                TextColor(lp.get_muted_foreground())
            };
            let name_style: Style = style! {
                FlexGrow(1.0)
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
                FontSize(13.0)
                name_weight
                TextColor(name_color)
                Overflow::Hidden
                TextOverflow::Ellipsis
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
            let row_node: NodeId = if parent_dir.is_empty() {
                let row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    Height(Length::Px(28.0))
                    FlexDirection::Row
                    AlignItems::Center
                    Gap(4.0)
                    Padding(Edges::new(0.0, 8.0, 0.0, left_pad))
                    Radius(row_radius)
                    Background(row_bg)
                    Overflow::Hidden
                    CursorIcon::Pointer
                };
                view! {
                    row {
                        style: row_style
                        on_click: on_click
                        text {
                            style: marker_style
                            { marker_text }
                        }
                        text {
                            style: name_style
                            { display_name }
                        }
                    }
                }
            } else {
                let parent_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FontSize(11.0)
                    TextColor(lp.get_muted_foreground())
                    Overflow::Hidden
                    TextOverflow::Ellipsis
                };
                let hit_col_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexDirection::Column
                    Gap(1.0)
                    Padding(Edges::new(4.0, 8.0, 4.0, 10.0))
                    Radius(row_radius)
                    Background(row_bg)
                    Overflow::Hidden
                    CursorIcon::Pointer
                };
                view! {
                    column {
                        style: hit_col_style
                        on_click: on_click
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
            out.push(row_node);
        }
        out
    };
    let tree_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(1.0)
        Padding(Edges::new(4.0, 6.0, 6.0, 6.0))
    };
    let tree_scroll_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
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
    let footer_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let build_footer_path = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let footer_text: String = selected_path_sig
            .get()
            .filter(|s: &String| !s.is_empty())
            .unwrap_or_else(|| EXP_FOOTER_NO_FILE.to_string());
        let txt_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(11.0)
            TextColor(lp.get_muted_foreground())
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
        FlexDirection::Row
        AlignItems::Center
        Padding(Edges::new(6.0, SPACE_SM, 6.0, SPACE_SM))
        FlexShrink(0.0)
    };
    let footer_bar: NodeId = view! {
        row {
            style: footer_style
            bind_children: build_footer_path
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
            { header_row }
            { filter_bar }
            { header_divider }
            { tree_scroll }
            { footer_divider }
            { footer_bar }
        }
    }
}

/// Mounts the read-only Center Stage Code Viewer and Git Diff panel filling available vertical height cleanly.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `f32` - Active viewport logical height for responsive full-height code display.
///
/// # Returns
///
/// - `NodeId` - Mounted read-only code stage panel handle.
#[must_use]
pub fn mount_code_viewer_panel(
    state: &AgentClientState,
    tokens: ThemeTokens,
    vp_height: f32,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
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
            tokens: tokens
        }
    };
    let st_back: AgentClientState = state.clone();
    let on_back = move |_: &UiEvent| {
        st_back.switch_center_view(WorkspaceCenterView::Chat);
    };
    let back_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_BACK_CHAT.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_back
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
            FontWeight::Medium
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
    let left_bar_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
        Overflow::Hidden
    };
    let right_bar_style: Style = style! {
        FlexShrink(0.0)
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let bar_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_XS)
        Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM))
        Background(pal.get_card())
        FlexShrink(0.0)
        Overflow::Hidden
    };
    let toolbar: NodeId = view! {
        row {
            style: bar_style
            row {
                style: left_bar_style
                { back_btn }
                { file_crumb_host }
            }
            row {
                style: right_bar_style
                { readonly_badge }
                { mode_seg }
            }
        }
    };
    let bar_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let code_max_h: f32 = (vp_height - 136.0).max(400.0);
    let diff_sig: Signal<Option<FileDiffPayload>> = state.get_latest_diff();
    let build_stage_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let active_mode: CodeStageMode = mode_sig.get();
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
    let body_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Padding(Edges::all(SPACE_SM))
        Overflow::Scroll
    };
    let inner_body_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let body_host: NodeId = view! {
        scroll {
            style: body_col_style
            column {
                style: inner_body_style
                bind_children: build_stage_body
            }
        }
    };
    let panel_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
        Overflow::Hidden
    };
    view! {
        column {
            style: panel_style
            { toolbar }
            { bar_divider }
            { body_host }
        }
    }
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
