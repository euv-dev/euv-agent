use super::*;

/// Mounts the `/explorer` Code Directory Explorer, Eva Syntax Preview, Inline Code Editor, Diff Viewer, and Git Clone page.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvPageScaffold` handle.
#[must_use]
pub fn mount_explorer_page(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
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
    let on_open_clone = move |_: &UiEvent| {
        let _: bool = clone_open_sig.set_if_changed(true);
    };
    let clone_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_CLONE.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_open_clone
        }
    };
    let st_diff: AgentClientState = state.clone();
    let on_diff = move |_: &UiEvent| {
        st_diff.preview_editor_diff();
    };
    let diff_btn: NodeId = view! {
        EuvButton {
            label: EXP_BTN_DIFF.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_diff
        }
    };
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
    let toolbar: NodeId = EuvToolbar::new(tokens)
        .surface(true)
        .left_item(refresh_btn)
        .left_item(clone_btn)
        .right_item(diff_btn)
        .right_item(save_btn)
        .mount();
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
        Gap(SPACE_SM)
    };
    let tree_host: NodeId = view! {
        column {
            style: tree_col_style
            bind_children: build_tree_children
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
    let tree_section: NodeId = EuvSection::new(EXP_SEC_TREE_TITLE.to_string(), tokens)
        .subtitle(EXP_SEC_TREE_SUB)
        .child(tree_host)
        .mount();
    let preview_sig: Signal<Option<FilePreviewPayload>> = state.get_file_preview();
    let build_preview_children = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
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
        let mut code_block: EuvCodeBlock =
            EuvCodeBlock::new(preview.get_content().clone(), live_tok);
        code_block.set_language(preview.get_language().clone());
        code_block.set_filename(Some(preview.get_rel_path().clone()));
        code_block.set_show_line_numbers(true);
        code_block.set_max_height(360.0);
        code_block.set_size_mode(EuvCodeBlockSizeMode::Fixed);
        vec![code_block.mount()]
    };
    let preview_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let preview_host: NodeId = view! {
        column {
            style: preview_col_style
            bind_children: build_preview_children
        }
    };
    let preview_section: NodeId = EuvSection::new(EXP_SEC_PREVIEW_TITLE.to_string(), tokens)
        .subtitle(EXP_SEC_PREVIEW_SUB)
        .child(preview_host)
        .mount();
    let editor_style: Style = style! {
        Width(Length::Percent(100.0))
        MinHeight(Length::Px(180.0))
    };
    let editor_node: NodeId = view! {
        EuvTextarea {
            value: state.get_editor_draft()
            placeholder: EXP_EDITOR_PLACEHOLDER.to_string()
            tokens: tokens
            style: Some(editor_style)
        }
    };
    let diff_sig: Signal<Option<FileDiffPayload>> = state.get_latest_diff();
    let build_diff_children = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let Some(diff) = diff_sig.get() else {
            return Vec::new();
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
    };
    let diff_col_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        Gap(SPACE_SM)
    };
    let diff_host: NodeId = view! {
        column {
            style: diff_col_style
            bind_children: build_diff_children
        }
    };
    let editor_section: NodeId = EuvSection::new(EXP_SEC_EDITOR_TITLE.to_string(), tokens)
        .subtitle(EXP_SEC_EDITOR_SUB)
        .child(editor_node)
        .child(diff_host)
        .mount();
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
    let modal_body: NodeId = view! {
        column {
            style: modal_col_style
            { url_field }
            { dir_field }
            { modal_actions }
        }
    };
    let clone_modal: NodeId = view! {
        EuvModal {
            open: state.get_clone_modal_open()
            title: EXP_CLONE_MODAL_TITLE.to_string()
            body: modal_body
            tokens: tokens
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(tree_host, select_scope);
        },
        (),
    );
    EuvPageScaffold::new(EXP_PAGE_TITLE.to_string(), tokens)
        .subtitle(EXP_PAGE_SUBTITLE)
        .eyebrow(EXP_PAGE_EYEBROW)
        .badge(EXP_PAGE_BADGE)
        .child(toolbar)
        .child(tree_section)
        .child(preview_section)
        .child(editor_section)
        .child(clone_modal)
        .mount()
}
