use super::*;

/// Mounts the 1:1 VS Code Explorer directory tree pane backed directly by `euv-ui`'s `vscode_explorer`
/// component (dynamic `vscode-icons` SVG icons, Eva Light/Dark Bold theme palette, and live Git decorations).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted VS Code Explorer tree pane handle.
#[must_use]
pub fn mount_code_tree_pane(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let theme_sig: Memo<ThemeTokens> = state.get_theme().get_tokens();
    let tree_sig: Signal<FileTreeNode> = state.get_workspace_tree();
    let git_sig: Signal<BTreeMap<String, VscodeGitStatus>> = state.get_git_statuses();
    let expanded_sig: Signal<BTreeSet<String>> = state.get_expanded_dirs();
    let filter_sig: Signal<String> = state.get_tree_filter_query();
    let selected_path_sig: Signal<Option<String>> = state.get_selected_file_path();
    let st_pane: AgentClientState = state.clone();
    let build_explorer_content = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = theme_sig.get();
        let mode: ThemeMode = live_tok.get_mode();
        let surface_bg: Color = live_tok.get_palette().get_background();
        let vsc: VscodeExplorerPalette =
            active_vscode_explorer_palette(mode).with_surface_bg(surface_bg, mode);
        let icon_theme: Arc<VscodeIconTheme> = active_vscode_icon_theme();
        let st_refresh: AgentClientState = st_pane.clone();
        let on_refresh = move |_: &UiEvent| {
            st_refresh.refresh_workspace_tree();
        };
        let refresh_btn: NodeId = mount_icon_action_btn(
            AppIconGlyph::Refresh,
            EXP_BTN_REFRESH,
            SHELL_ICON_BTN_SM_PX,
            live_tok,
            on_refresh,
        );
        let top_title_style: Style = style! {
            FontSize(VSCODE_EXPLORER_HEADER_FONT_SIZE)
            FontWeight::Normal
            TextColor(vsc.get_section_fg())
        };
        let actions_style: Style = style! {
            FlexDirection::Row
            AlignItems::Center
            Gap(4.0)
            FlexShrink(0.0)
        };
        let top_bar_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(32.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            Padding(Edges::new(0.0, 8.0, 0.0, 12.0))
            Background(vsc.get_sidebar_bg())
            FlexShrink(0.0)
        };
        let top_bar: NodeId = view! {
            row {
                style: top_bar_style
                text {
                    style: top_title_style
                    { EXP_TREE_PANE_TITLE }
                }
                row {
                    style: actions_style
                    { refresh_btn }
                }
            }
        };
        let ws_upper: String = st_pane.workspace_folder_name().to_ascii_uppercase();
        let section_chev_style: Style = style! {
            Width(Length::Px(14.0))
            Height(Length::Px(14.0))
            FlexShrink(0.0)
        };
        let sec_chev_col: Color = vsc.get_chevron_fg();
        let paint_sec_chev = move |bounds: Rect, dl: &mut DisplayList| {
            draw_disclosure_chevron(true, bounds, dl, sec_chev_col);
        };
        let section_title_style: Style = style! {
            FontSize(VSCODE_EXPLORER_HEADER_FONT_SIZE)
            FontWeight::Bold
            TextColor(vsc.get_section_fg())
            Overflow::Hidden
            TextOverflow::Ellipsis
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
        };
        let section_hdr_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(VSCODE_EXPLORER_ROW_HEIGHT))
            FlexDirection::Row
            AlignItems::Center
            Gap(4.0)
            Padding(Edges::new(0.0, 8.0, 0.0, 6.0))
            Background(vsc.get_section_bg())
            Border::new(1.0, vsc.get_border())
            FlexShrink(0.0)
        };
        let section_header: NodeId = view! {
            row {
                style: section_hdr_style
                canvas {
                    style: section_chev_style
                    painter: paint_sec_chev
                }
                text {
                    style: section_title_style
                    { ws_upper }
                }
            }
        };
        let filter_input: NodeId = view! {
            EuvInput {
                value: st_pane.get_tree_filter_query()
                placeholder: EXP_TREE_FILTER_PLACEHOLDER.to_string()
                tokens: live_tok
            }
        };
        let filter_wrap_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::new(6.0, 8.0, 6.0, 8.0))
            Background(vsc.get_sidebar_bg())
            FlexShrink(0.0)
        };
        let filter_bar: NodeId = view! {
            column {
                style: filter_wrap_style
                { filter_input }
            }
        };
        let hairline_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(1.0))
            Background(vsc.get_border())
            FlexShrink(0.0)
        };
        let top_hairline: NodeId = view! {
            view {
                style: hairline_style
            }
        };
        let st_rows: AgentClientState = st_pane.clone();
        let build_tree_rows = move || -> Vec<NodeId> {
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
            let git_map: BTreeMap<String, VscodeGitStatus> = git_sig.get();
            let flat_rows: Vec<CodeTreeVisibleRow> =
                flatten_visible_tree_rows(&root_node, &expanded, &query);
            if flat_rows.is_empty() {
                let no_match_style: Style = style! {
                    FontSize(12.0)
                    TextColor(vsc.get_muted_fg())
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
            let vscode_rows: Vec<EuvVscodeExplorerRow> = flat_rows
                .into_iter()
                .map(|entry: CodeTreeVisibleRow| {
                    let rel: String = entry.get_rel_path().clone();
                    let status: VscodeGitStatus =
                        git_map.get(&rel).copied().unwrap_or(VscodeGitStatus::Clean);
                    EuvVscodeExplorerRow::new(
                        rel,
                        entry.get_display_name().clone(),
                        entry.get_parent_dir().clone(),
                        entry.get_depth(),
                        entry.get_is_dir(),
                        entry.get_is_expanded(),
                        status,
                    )
                })
                .collect();
            let st_click: AgentClientState = st_rows.clone();
            mount_vscode_explorer_rows(
                &vscode_rows,
                active_sel.as_deref(),
                mode,
                vsc,
                &icon_theme,
                move |path: &str, is_dir: bool| {
                    if is_dir {
                        st_click.toggle_tree_dir(path);
                    } else {
                        st_click.open_file_preview(path);
                    }
                },
            )
        };
        let tree_col_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(0.0)
            Padding(Edges::new(2.0, VSCODE_EXPLORER_ROW_INSET_X, 4.0, VSCODE_EXPLORER_ROW_INSET_X))
            Background(vsc.get_sidebar_bg())
        };
        let tree_scroll_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexGrow(1.0)
            MinHeight(Length::Px(0.0))
            Background(vsc.get_sidebar_bg())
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
        let footer_hairline: NodeId = view! {
            view {
                style: hairline_style
            }
        };
        let build_footer_path = move || -> Vec<NodeId> {
            let footer_text: String = selected_path_sig
                .get()
                .filter(|s: &String| !s.is_empty())
                .unwrap_or_else(|| EXP_FOOTER_NO_FILE.to_string());
            let txt_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(11.0)
                TextColor(vsc.get_muted_fg())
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
            Height(Length::Px(24.0))
            FlexDirection::Row
            AlignItems::Center
            Padding(Edges::new(0.0, 8.0, 0.0, 10.0))
            Background(vsc.get_sidebar_bg())
            FlexShrink(0.0)
        };
        let footer_bar: NodeId = view! {
            row {
                style: footer_style
                bind_children: build_footer_path
            }
        };
        let inner_pane_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Percent(100.0))
            FlexDirection::Column
            Background(vsc.get_sidebar_bg())
            Overflow::Hidden
        };
        let inner_pane: NodeId = view! {
            column {
                style: inner_pane_style
                { top_bar }
                { section_header }
                { filter_bar }
                { top_hairline }
                { tree_scroll }
                { footer_hairline }
                { footer_bar }
            }
        };
        vec![inner_pane]
    };
    let pal: ThemePalette = tokens.get_palette();
    let outer_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_card())
        Overflow::Hidden
    };
    view! {
        column {
            style: outer_style
            bind_children: build_explorer_content
        }
    }
}

/// Mounts the wide read-only Code & Git Diff Viewer modal overlay triggered directly when clicking any file in Explorer (Desktop, Tablet, or Mobile Drawer).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted fixed-position read-only Code Viewer modal portal handle.
#[must_use]
pub fn mount_code_viewer_modal(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mut ctx: Context = current_context();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let open: Signal<bool> = state.get_code_modal_open();
    let init_open: bool = open.get_untracked();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let vp_sig: Signal<Size> = use_viewport_size();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_safe_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0) + SPACE_MD,
        init_safe.get_right().max(0.0) + SPACE_MD,
        init_safe.get_bottom().max(0.0) + SPACE_MD,
        init_safe.get_left().max(0.0) + SPACE_MD,
    );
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
            tokens: init_tok
        }
    };
    let st_close: AgentClientState = state.clone();
    let on_close = move |_: &UiEvent| {
        st_close.close_overlay(OverlayLayer::CodeViewer);
    };
    let close_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        EXP_BTN_CLOSE_MODAL,
        SHELL_ICON_BTN_SIZE_PX,
        init_tok,
        on_close,
    );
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
            FontWeight::SemiBold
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
    let right_bar_style: Style = style! {
        FlexShrink(0.0)
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let header_bar_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Background(pal.get_card())
        FlexShrink(0.0)
        Overflow::Hidden
    };
    let header_bar: NodeId = view! {
        row {
            style: header_bar_style
            { file_crumb_host }
            row {
                style: right_bar_style
                { readonly_badge }
                { mode_seg }
                { close_btn }
            }
        }
    };
    let bar_divider: NodeId = EuvDivider::horizontal(init_tok).mount();
    let diff_sig: Signal<Option<FileDiffPayload>> = state.get_latest_diff();
    let build_stage_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let active_mode: CodeStageMode = mode_sig.get();
        let _vp: Size = vp_sig.get();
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
                let code_block: NodeId = EuvCodeBlock::new(preview.get_content().clone(), live_tok)
                    .language(preview.get_language().clone())
                    .filename(preview.get_rel_path().clone())
                    .show_line_numbers(true)
                    .size_mode(EuvCodeBlockSizeMode::Fixed)
                    .fill_height(true)
                    .mount();
                vec![code_block]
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
                let fill_style: Style = style! {
                    Width(Length::Percent(100.0))
                    Height(Length::Percent(100.0))
                    FlexGrow(1.0)
                    MinHeight(Length::Px(0.0))
                };
                let viewer: NodeId = EuvDiffViewer::new(
                    diff.get_old_text().clone(),
                    diff.get_new_text().clone(),
                    live_tok,
                )
                .old_title(format!("{DIFF_HEADER_BEFORE} ({})", diff.get_rel_path()))
                .new_title(format!("{DIFF_HEADER_AFTER} ({})", diff.get_rel_path()))
                .mode(DiffViewMode::Unified)
                .style(fill_style)
                .mount();
                vec![viewer]
            }
        }
    };
    let init_mobile: bool = AgentClientState::classify_viewport(vp_sig.get_untracked().get_width())
        == WorkspaceViewportMode::Mobile;
    let body_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Padding(if init_mobile { Edges::all(0.0) } else { Edges::all(SPACE_SM) })
        Background(pal.get_background())
        Overflow::Hidden
    };
    let body_host: NodeId = view! {
        column {
            style: body_host_style
            bind_children: build_stage_body
        }
    };
    let init_portal_pad: Edges = if init_mobile {
        Edges::new(
            init_safe.get_top().max(0.0),
            init_safe.get_right().max(0.0),
            init_safe.get_bottom().max(0.0),
            init_safe.get_left().max(0.0),
        )
    } else {
        init_safe_pad
    };
    let portal_style: Style = style! {
        Position::Fixed
        Inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        Padding(init_portal_pad)
        JustifyContent::Center
        AlignItems::Center
        Background(if init_mobile { pal.get_background() } else { pal.get_overlay() })
        if init_open { PointerEvents::Auto } else { PointerEvents::None }
        StopScrollPropagation(true)
        ZIndex(Z_INDEX_MODAL + 10)
        if init_open { Display::Flex } else { Display::None }
    };
    let dialog_style: Style = if init_mobile {
        style! {
            Width(Length::Percent(100.0))
            MaxWidth(Length::Percent(100.0))
            Height(Length::Percent(100.0))
            MaxHeight(Length::Percent(100.0))
            FlexDirection::Column
            Background(pal.get_background())
            Border::new(0.0, COLOR_TRANSPARENT)
            Radius(0.0)
            Overflow::Hidden
        }
    } else {
        style! {
            Width(Length::Percent(95.0))
            MaxWidth(Length::Px(EXP_CODE_MODAL_MAX_WIDTH))
            Height(Length::Percent(92.0))
            MaxHeight(Length::Percent(94.0))
            FlexDirection::Column
            Background(pal.get_card())
            Border::new(geo.get_border_width(), pal.get_border())
            Radius(geo.get_radius_xl())
            Overflow::Hidden
            geo.get_shadow_lg()
        }
    };
    let dismiss_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        JustifyContent::Center
        AlignItems::Center
    };
    let mut dismiss_wrap: NodeId = NodeId::default();
    let mut dialog: NodeId = NodeId::default();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            column {
                node_ref: dismiss_wrap
                style: dismiss_wrap_style
                column {
                    node_ref: dialog
                    style: dialog_style
                    role: A11yRole::Dialog
                    a11y_label: EXP_CODE_MODAL_A11Y.to_string()
                    { header_bar }
                    { bar_divider }
                    { body_host }
                }
            }
        }
    };
    let st_dismiss: AgentClientState = state.clone();
    ctx.on_click(dismiss_wrap, move |ui_event: &UiEvent| {
        let is_mob: bool = AgentClientState::classify_viewport(vp_sig.get_untracked().get_width())
            == WorkspaceViewportMode::Mobile;
        if !is_mob && ui_event.get_target() == dismiss_wrap {
            st_dismiss.close_overlay(OverlayLayer::CodeViewer);
        }
    });
    for key_target in [dismiss_wrap, dialog].into_iter() {
        let st_key: AgentClientState = state.clone();
        ctx.on_key(key_target, move |ev: &UiEvent| {
            if matches!(
                ev.get_kind(),
                UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && st_key.is_top_overlay(OverlayLayer::CodeViewer)
            {
                let _: bool = st_key.pop_top_overlay();
            }
        });
    }
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let (modal_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect =
            EuvOverlayStack::bind_signal(open, EXP_CODE_MODAL_OVERLAY_NAME, Z_INDEX_MODAL);
        let _: Effect = Effect::new(move || {
            let next_z: i32 = st_z.overlay_z_index(OverlayLayer::CodeViewer);
            handle_z.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_z_index(next_z);
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let cur_vp: Size = vp_sig.get();
            let is_mob: bool = AgentClientState::classify_viewport(cur_vp.get_width())
                == WorkspaceViewportMode::Mobile;
            let live_tok: ThemeTokens = live_tokens_untracked(tokens);
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let next_pad: Edges = if is_mob {
                Edges::new(
                    safe.get_top().max(0.0),
                    safe.get_right().max(0.0),
                    safe.get_bottom().max(0.0),
                    safe.get_left().max(0.0),
                )
            } else {
                Edges::new(
                    safe.get_top().max(0.0) + SPACE_MD,
                    safe.get_right().max(0.0) + SPACE_MD,
                    safe.get_bottom().max(0.0) + SPACE_MD,
                    safe.get_left().max(0.0) + SPACE_MD,
                )
            };
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(if is_mob {
                                lp.get_background()
                            } else {
                                lp.get_overlay()
                            }));
                        tree.mark_dirty(backdrop, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(dialog) {
                        if is_mob {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Percent(100.0))
                                .set_max_width(Length::Percent(100.0))
                                .set_height(Length::Percent(100.0))
                                .set_max_height(Length::Percent(100.0));
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(lp.get_background()))
                                .set_border(Border::new(0.0, COLOR_TRANSPARENT))
                                .set_radius(CornerRadius::default())
                                .set_shadow(None);
                        } else {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Percent(95.0))
                                .set_max_width(Length::Px(EXP_CODE_MODAL_MAX_WIDTH))
                                .set_height(Length::Percent(92.0))
                                .set_max_height(Length::Percent(94.0));
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(lp.get_card()))
                                .set_border(Border::new(lg.get_border_width(), lp.get_border()))
                                .set_radius(CornerRadius::all(lg.get_radius_xl()))
                                .set_shadow(Some(lg.get_shadow_lg()));
                        }
                        tree.mark_dirty(dialog, DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(body_host) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_padding(if is_mob {
                                Edges::all(0.0)
                            } else {
                                Edges::all(SPACE_SM)
                            });
                        tree.mark_dirty(body_host, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_open: bool = st_vis.is_layer_visible(OverlayLayer::CodeViewer);
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if !is_open {
                        tree.clear_subtree_hover(backdrop);
                    }
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if is_open {
                                Display::Flex
                            } else {
                                Display::None
                            });
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_pointer_events(if is_open {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            });
                        let dirty_flags: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
                        tree.mark_dirty(backdrop, dirty_flags);
                    }
                },
                (),
            );
        })
    });
    attach_live_theme_remap(state, backdrop, init_tok);
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(backdrop, modal_scope);
        },
        (),
    );
    backdrop
}

/// Mounts the safe-area-aware Mobile Files Explorer slide-over drawer containing the 1:1 VS Code directory tree; clicking any file closes the drawer and opens the wide read-only Code Viewer modal.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted safe-area slide-over drawer portal handle.
#[must_use]
pub fn mount_mobile_files_drawer(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mut ctx: Context = current_context();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let open: Signal<bool> = state.get_mobile_files_drawer_open();
    let init_open: bool = open.get_untracked();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_safe_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0),
        init_safe.get_right().max(0.0),
        init_safe.get_bottom().max(0.0),
        init_safe.get_left().max(0.0),
    );
    let st_close: AgentClientState = state.clone();
    let on_close = move |_: &UiEvent| {
        st_close.close_overlay(OverlayLayer::MobileFilesDrawer);
    };
    let close_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        EXP_BTN_CLOSE_MODAL,
        SHELL_ICON_BTN_SIZE_PX,
        init_tok,
        on_close,
    );
    let title_style: Style = style! {
        FontSize(geo.get_font_body())
        FontWeight::SemiBold
        TextColor(pal.get_foreground())
    };
    let hdr_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM))
        Background(pal.get_card())
        FlexShrink(0.0)
    };
    let hdr_row: NodeId = view! {
        row {
            style: hdr_style
            text {
                style: title_style
                { SHELL_DRAWER_FILES_TITLE }
            }
            { close_btn }
        }
    };
    let hdr_div: NodeId = EuvDivider::horizontal(init_tok).mount();
    let tree_body: NodeId = mount_code_tree_pane(state, init_tok);
    let body_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Overflow::Hidden
    };
    let panel_style: Style = style! {
        Width(Length::Percent(86.0))
        MaxWidth(Length::Px(340.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_card())
        Border::new(geo.get_border_width(), pal.get_border())
        Overflow::Hidden
        geo.get_shadow_lg()
    };
    let dismiss_row_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Row
        JustifyContent::End
        AlignItems::Stretch
    };
    let portal_style: Style = style! {
        Position::Fixed
        Inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        Padding(init_safe_pad)
        FlexDirection::Column
        Background(pal.get_overlay())
        if init_open { PointerEvents::Auto } else { PointerEvents::None }
        StopScrollPropagation(true)
        ZIndex(Z_INDEX_DRAWER)
        if init_open { Display::Flex } else { Display::None }
    };
    let mut dismiss_row: NodeId = NodeId::default();
    let mut panel: NodeId = NodeId::default();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            row {
                node_ref: dismiss_row
                style: dismiss_row_style
                column {
                    node_ref: panel
                    style: panel_style
                    role: A11yRole::Dialog
                    a11y_label: EXP_MOBILE_FILES_A11Y.to_string()
                    { hdr_row }
                    { hdr_div }
                    column {
                        style: body_wrap_style
                        { tree_body }
                    }
                }
            }
        }
    };
    let st_dismiss: AgentClientState = state.clone();
    ctx.on_click(dismiss_row, move |ui_event: &UiEvent| {
        if ui_event.get_target() == dismiss_row {
            st_dismiss.close_overlay(OverlayLayer::MobileFilesDrawer);
        }
    });
    for key_target in [dismiss_row, panel].into_iter() {
        let st_key: AgentClientState = state.clone();
        ctx.on_key(key_target, move |ev: &UiEvent| {
            if matches!(
                ev.get_kind(),
                UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && st_key.is_top_overlay(OverlayLayer::MobileFilesDrawer)
            {
                let _: bool = st_key.pop_top_overlay();
            }
        });
    }
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let (drawer_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect =
            EuvOverlayStack::bind_signal(open, EXP_MOBILE_FILES_OVERLAY_NAME, Z_INDEX_DRAWER);
        let _: Effect = Effect::new(move || {
            let next_z: i32 = st_z.overlay_z_index(OverlayLayer::MobileFilesDrawer);
            handle_z.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_z_index(next_z);
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = Edges::new(
                safe.get_top().max(0.0),
                safe.get_right().max(0.0),
                safe.get_bottom().max(0.0),
                safe.get_left().max(0.0),
            );
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        let dirty_safe: u16 = DIRTY_LAYOUT + DIRTY_PAINT;
                        tree.mark_dirty(backdrop, dirty_safe);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_open: bool = st_vis.is_layer_visible(OverlayLayer::MobileFilesDrawer);
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if !is_open {
                        tree.clear_subtree_hover(backdrop);
                    }
                    if let Some(node) = tree.get_node_mut(backdrop) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if is_open {
                                Display::Flex
                            } else {
                                Display::None
                            });
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_pointer_events(if is_open {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            });
                        let dirty_flags: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
                        tree.mark_dirty(backdrop, dirty_flags);
                    }
                },
                (),
            );
        })
    });
    attach_live_theme_remap(state, backdrop, init_tok);
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(backdrop, drawer_scope);
        },
        (),
    );
    backdrop
}
