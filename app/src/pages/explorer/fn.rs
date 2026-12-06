use super::*;

/// Mounts the persistent right Codex Code Tree pane; clicking any file immediately previews its code in the Center Stage.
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
    let title_style: Style = style! {
        FontSize(geo.get_font_body())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let actions_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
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
                { EXP_TREE_PANE_TITLE }
            }
            row {
                style: actions_style
                { refresh_btn }
                { clone_btn }
            }
        }
    };
    let header_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let tree_sig: Signal<FileTreeNode> = state.get_workspace_tree();
    let selected_path_sig: Signal<Option<String>> = state.get_selected_file_path();
    let build_tree_children = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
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
        let euv_root: EuvTreeNode = convert_file_tree_to_euv_node(&root_node);
        let tree_widget: NodeId = view! {
            EuvTree {
                roots: vec![euv_root]
                selected: selected_path_sig
                tokens: live_tok
            }
        };
        vec![tree_widget]
    };
    let tree_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Padding(Edges::all(SPACE_SM))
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
                bind_children: build_tree_children
            }
        }
    };
    let st_open_watch: AgentClientState = state.clone();
    let last_opened: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let (select_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if let Some(chosen) = selected_path_sig.get() {
                let already: bool = *last_opened.borrow() == chosen;
                let is_dir: bool = tree_sig.get_untracked().is_directory_at(&chosen);
                if !already && !chosen.is_empty() && !is_dir {
                    *last_opened.borrow_mut() = chosen.clone();
                    st_open_watch.open_file_preview(&chosen);
                }
            }
        })
    });
    let pane_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
    };
    let pane_node: NodeId = view! {
        column {
            style: pane_style
            { header_row }
            { header_divider }
            { tree_scroll }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(pane_node, select_scope);
        },
        (),
    );
    pane_node
}

/// Mounts the Center Stage Code Viewer, Inline Editor, and Unified Diff panel opened when clicking a file in the right code tree.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted code stage panel handle.
#[must_use]
pub fn mount_code_viewer_panel(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mode_sig: Signal<CodeStageMode> = state.get_code_stage_mode();
    let mode_idx: Signal<usize> = Signal::new(match mode_sig.get_untracked() {
        CodeStageMode::Preview => 0,
        CodeStageMode::Edit => 1,
        CodeStageMode::Diff => 2,
    });
    let mode_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                EXP_MODE_PREVIEW.to_string(),
                EXP_MODE_EDIT.to_string(),
                EXP_MODE_DIFF.to_string(),
            ]
            selected: mode_idx
            tokens: tokens
        }
    };
    let st_diff_watch: AgentClientState = state.clone();
    let (mode_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let ext_idx: usize = match mode_sig.get() {
                CodeStageMode::Preview => 0,
                CodeStageMode::Edit => 1,
                CodeStageMode::Diff => 2,
            };
            let _: bool = mode_idx.set_if_changed(ext_idx);
        });
        Effect::new(move || {
            let next_mode: CodeStageMode = match mode_idx.get() {
                1 => CodeStageMode::Edit,
                2 => CodeStageMode::Diff,
                _ => CodeStageMode::Preview,
            };
            if mode_sig.get_untracked() != next_mode {
                let _: bool = mode_sig.set_if_changed(next_mode);
            }
            if next_mode == CodeStageMode::Diff {
                st_diff_watch.preview_editor_diff();
            }
        })
    });
    let st_save: AgentClientState = state.clone();
    let on_save = move |_: &UiEvent| {
        st_save.save_active_file();
    };
    let save_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_SAVE.to_string()
            tokens: tokens
            small()
            on_click: on_save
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
    let build_file_badge = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let label: String = match preview_sig.get() {
            Some(preview) => {
                format!("{} ({})", preview.get_rel_path(), preview.get_language())
            }
            None => EXP_EMPTY_TITLE.to_string(),
        };
        let badge: NodeId = view! {
            EuvBadge {
                label: label
                tone: EuvTone::Neutral
                tokens: live_tok
            }
        };
        vec![badge]
    };
    let badge_row_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
    };
    let file_badge_host: NodeId = view! {
        row {
            style: badge_row_style
            bind_children: build_file_badge
        }
    };
    let toolbar: NodeId = EuvToolbar::new(tokens)
        .surface(true)
        .left_item(file_badge_host)
        .right_item(mode_seg)
        .right_item(save_btn)
        .right_item(back_btn)
        .mount();
    let draft_sig: Signal<String> = state.get_editor_draft();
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
                code_block.set_max_height(560.0);
                code_block.set_size_mode(EuvCodeBlockSizeMode::Fixed);
                vec![code_block.mount()]
            }
            CodeStageMode::Edit => {
                let editor_style: Style = style! {
                    Width(Length::Percent(100.0))
                    MinHeight(Length::Px(420.0))
                };
                let editor: NodeId = view! {
                    EuvTextarea {
                        value: draft_sig
                        placeholder: EXP_EDITOR_PLACEHOLDER.to_string()
                        tokens: live_tok
                        style: Some(editor_style)
                    }
                };
                vec![editor]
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
        Gap(SPACE_SM)
    };
    let body_host: NodeId = view! {
        column {
            style: body_col_style
            bind_children: build_stage_body
        }
    };
    let panel_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
        Padding(Edges::all(SPACE_SM))
    };
    let panel_node: NodeId = view! {
        column {
            style: panel_style
            { toolbar }
            { body_host }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(panel_node, mode_scope);
        },
        (),
    );
    panel_node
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
