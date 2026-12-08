use super::*;

/// Extracts a concise folder display name from a canonical workspace directory path.
///
/// # Arguments
///
/// - `&str` - Workspace directory path string.
///
/// # Returns
///
/// - `String` - Final directory segment, or the trimmed path when no segment is available.
#[must_use]
fn workspace_chip_label(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(OsStr::to_str)
        .filter(|name: &&str| !name.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| path.to_string())
}

/// Mounts the collapsible inline Workspace Directory Switcher bar (path input, `Open`, `..`, desktop `Browse`, and clickable `Recent` chips) inside the Explorer pane.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<bool>` - Reactive open/collapsed flag for the switcher bar.
/// - `ThemeTokens` - Active design tokens.
/// - `VscodeExplorerPalette` - Active VS Code Explorer palette for seamless surface matching.
///
/// # Returns
///
/// - `NodeId` - Mounted collapsible workspace switcher host node.
#[must_use]
fn mount_workspace_switcher_bar(
    state: &AgentClientState,
    switcher_open: Signal<bool>,
    tokens: ThemeTokens,
    vsc: VscodeExplorerPalette,
) -> NodeId {
    let ws_path_sig: Signal<String> = state.get_workspace_path();
    let recent_sig: Signal<Vec<String>> = state.get_recent_workspaces();
    let init_ws: String = ws_path_sig.get_untracked();
    let draft_sig: Signal<String> = Signal::new(init_ws.clone());
    let last_synced_ws: Rc<RefCell<String>> = Rc::new(RefCell::new(init_ws));
    let err_sig: Signal<String> = Signal::new(String::new());
    let st_bar: AgentClientState = state.clone();
    let build_switcher = move || -> Vec<NodeId> {
        if !switcher_open.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let active_path: String = ws_path_sig.get();
        if *last_synced_ws.borrow() != active_path {
            *last_synced_ws.borrow_mut() = active_path.clone();
            let _: bool = draft_sig.set_if_changed(active_path.clone());
        }
        let path_input: NodeId = view! {
            EuvInput {
                value: draft_sig
                placeholder: EXP_WS_INPUT_PLACEHOLDER.to_string()
                tokens: live_tok
            }
        };
        let st_open: AgentClientState = st_bar.clone();
        let on_open = move |_: &UiEvent| {
            let raw: String = draft_sig.get_untracked();
            match st_open.switch_workspace_root(&raw) {
                Ok(canonical) => {
                    let _: bool = draft_sig.set_if_changed(canonical);
                    let _: bool = err_sig.set_if_changed(String::new());
                    let _: bool = switcher_open.set_if_changed(false);
                }
                Err(msg) => {
                    let _: bool = err_sig.set_if_changed(msg);
                }
            }
        };
        let open_btn: NodeId = view! {
            EuvButton {
                label: EXP_WS_BTN_OPEN.to_string()
                tokens: live_tok
                small()
                on_click: on_open
            }
        };
        let st_parent: AgentClientState = st_bar.clone();
        let on_parent = move |_: &UiEvent| match st_parent.switch_workspace_root(EXP_WS_PARENT_PATH)
        {
            Ok(canonical) => {
                let _: bool = draft_sig.set_if_changed(canonical);
                let _: bool = err_sig.set_if_changed(String::new());
            }
            Err(msg) => {
                let _: bool = err_sig.set_if_changed(msg);
            }
        };
        let parent_btn: NodeId = view! {
            EuvButton {
                label: EXP_WS_BTN_PARENT.to_string()
                tokens: live_tok
                outline()
                small()
                on_click: on_parent
            }
        };
        let show_browse: bool = cfg!(not(any(
            target_arch = "wasm32",
            target_os = "android",
            target_os = "ios"
        )));
        let browse_btn: Option<NodeId> = if show_browse {
            let st_browse: AgentClientState = st_bar.clone();
            let on_browse = move |_: &UiEvent| {
                let _: bool = err_sig.set_if_changed(String::new());
                st_browse.pick_workspace_directory_native();
            };
            let btn: NodeId = view! {
                EuvButton {
                    label: EXP_WS_BTN_BROWSE.to_string()
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_browse
                }
            };
            Some(btn)
        } else {
            None
        };
        let action_row_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            FlexWrap::Wrap
            AlignItems::Center
            Gap(4.0)
        };
        let action_row: NodeId = view! {
            row {
                style: action_row_style
                { open_btn }
                { parent_btn }
                if let Some(btn) = browse_btn {
                    { btn }
                }
            }
        };
        let recent_paths: Vec<String> = recent_sig.get();
        let recent_section: Option<NodeId> = if recent_paths.is_empty() {
            None
        } else {
            let recent_lbl_style: Style = style! {
                FontSize(10.5)
                FontWeight::Medium
                TextColor(vsc.get_muted_fg())
            };
            let chips_row_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Row
                FlexWrap::Wrap
                AlignItems::Center
                Gap(4.0)
            };
            let chips_row: NodeId = view! {
                row {
                    style: chips_row_style
                }
            };
            let ctx: Context = current_context();
            for recent_entry in recent_paths.into_iter() {
                let is_active: bool = recent_entry == active_path;
                let chip_label: String = workspace_chip_label(&recent_entry);
                let chip_bg: Color = if is_active {
                    lp.get_accent()
                } else {
                    COLOR_TRANSPARENT
                };
                let chip_fg: Color = if is_active {
                    lp.get_foreground()
                } else {
                    vsc.get_muted_fg()
                };
                let chip_style: Style = style! {
                    Height(Length::Px(24.0))
                    FlexDirection::Row
                    AlignItems::Center
                    Padding(Edges::new(0.0, 8.0, 0.0, 8.0))
                    Radius(RADIUS_PILL)
                    Background(chip_bg)
                    Border::new(lg.get_border_width(), lp.get_border())
                    CursorIcon::Pointer
                    FlexShrink(0.0)
                };
                let chip_hover: Style = style! {
                    Radius(RADIUS_PILL)
                    Background(lp.get_accent())
                    Border::new(lg.get_border_width(), lp.get_border())
                };
                let chip_txt_style: Style = style! {
                    FontSize(11.0)
                    FontWeight::Medium
                    TextColor(chip_fg)
                    PointerEvents::None
                };
                let target_path: String = recent_entry.clone();
                let st_chip: AgentClientState = st_bar.clone();
                let on_chip = move |_: &UiEvent| match st_chip.switch_workspace_root(&target_path) {
                    Ok(canonical) => {
                        let _: bool = draft_sig.set_if_changed(canonical);
                        let _: bool = err_sig.set_if_changed(String::new());
                        let _: bool = switcher_open.set_if_changed(false);
                    }
                    Err(msg) => {
                        let _: bool = err_sig.set_if_changed(msg);
                    }
                };
                let chip_node: NodeId = view! {
                    row {
                        style: chip_style
                        role: A11yRole::Button
                        a11y_label: recent_entry
                        on_click: on_chip
                        text {
                            style: chip_txt_style
                            { chip_label }
                        }
                    }
                };
                let hover_paint: PaintStyle = chip_hover.get_paint();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(chip_node) {
                            let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                        }
                        tree.append_child(chips_row, chip_node);
                    },
                    (),
                );
            }
            let recent_col_style: Style = style! {
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(4.0)
            };
            let sec: NodeId = view! {
                column {
                    style: recent_col_style
                    text {
                        style: recent_lbl_style
                        { EXP_WS_RECENT_LABEL }
                    }
                    { chips_row }
                }
            };
            Some(sec)
        };
        let err_text: String = err_sig.get();
        let err_node: Option<NodeId> = if err_text.is_empty() {
            None
        } else {
            let err_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(11.0)
                TextColor(lp.get_destructive())
            };
            let node: NodeId = view! {
                text {
                    style: err_style
                    { err_text }
                }
            };
            Some(node)
        };
        let bar_style: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(6.0)
            Padding(Edges::new(6.0, 8.0, 8.0, 8.0))
            Background(vsc.get_section_bg())
            Border::new(1.0, vsc.get_border())
            FlexShrink(0.0)
        };
        let bar_node: NodeId = view! {
            column {
                style: bar_style
                { path_input }
                { action_row }
                if let Some(recent_sec) = recent_section {
                    { recent_sec }
                }
                if let Some(err_n) = err_node {
                    { err_n }
                }
            }
        };
        vec![bar_node]
    };
    let host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    view! {
        column {
            style: host_style
            bind_children: build_switcher
        }
    }
}

/// Mounts the 1:1 VS Code Explorer directory tree pane backed directly by `euv-ui`'s `vscode_explorer`
/// component (dynamic `vscode-icons` SVG icons, Eva Light/Dark Bold theme palette, inline workspace switcher, and live Git decorations).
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
    let ws_path_sig: Signal<String> = state.get_workspace_path();
    let switcher_open: Signal<bool> = Signal::new(false);
    let st_pane: AgentClientState = state.clone();
    let build_explorer_content = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = theme_sig.get();
        let mode: ThemeMode = live_tok.get_mode();
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let surface_bg: Color = lp.get_background();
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
        let section_chev_style: Style = style! {
            Width(Length::Px(14.0))
            Height(Length::Px(14.0))
            FlexShrink(0.0)
            PointerEvents::None
        };
        let paint_sec_chev = move |bounds: Rect, dl: &mut DisplayList| {
            let cur_tok: ThemeTokens = live_tokens_untracked(live_tok);
            let cur_mode: ThemeMode = cur_tok.get_mode();
            let cur_bg: Color = cur_tok.get_palette().get_background();
            let cur_vsc: VscodeExplorerPalette =
                active_vscode_explorer_palette(cur_mode).with_surface_bg(cur_bg, cur_mode);
            draw_disclosure_chevron(true, bounds, dl, cur_vsc.get_chevron_fg());
        };
        let build_ws_name = move || -> Vec<NodeId> {
            let cur_path: String = ws_path_sig.get();
            let ws_upper: String = workspace_chip_label(&cur_path).to_ascii_uppercase();
            let section_title_style: Style = style! {
                FontSize(VSCODE_EXPLORER_HEADER_FONT_SIZE)
                FontWeight::Bold
                TextColor(vsc.get_section_fg())
                Overflow::Hidden
                TextOverflow::Ellipsis
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
                PointerEvents::None
            };
            let title_node: NodeId = view! {
                text {
                    style: section_title_style
                    { ws_upper }
                }
            };
            vec![title_node]
        };
        let ws_name_host_style: Style = style! {
            FlexDirection::Row
            AlignItems::Center
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            Overflow::Hidden
            PointerEvents::None
        };
        let ws_name_host: NodeId = view! {
            row {
                style: ws_name_host_style
                bind_children: build_ws_name
            }
        };
        let switch_pill_style: Style = style! {
            Height(Length::Px(18.0))
            FlexDirection::Row
            AlignItems::Center
            Padding(Edges::new(0.0, 6.0, 0.0, 6.0))
            Radius(RADIUS_PILL)
            Background(COLOR_TRANSPARENT)
            Border::new(lg.get_border_width(), lp.get_border())
            FlexShrink(0.0)
            PointerEvents::None
        };
        let switch_pill_txt_style: Style = style! {
            FontSize(10.0)
            FontWeight::Medium
            TextColor(vsc.get_muted_fg())
            PointerEvents::None
        };
        let on_toggle_switcher = move |_: &UiEvent| {
            let cur: bool = switcher_open.get_untracked();
            let _: bool = switcher_open.set_if_changed(!cur);
        };
        let section_hdr_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(VSCODE_EXPLORER_ROW_HEIGHT + 4.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            Gap(4.0)
            Padding(Edges::new(0.0, 8.0, 0.0, 6.0))
            Background(vsc.get_section_bg())
            Border::new(1.0, vsc.get_border())
            CursorIcon::Pointer
            FlexShrink(0.0)
        };
        let section_hdr_hover: Style = style! {
            Background(lp.get_accent())
            Border::new(1.0, vsc.get_border())
        };
        let section_header: NodeId = view! {
            row {
                style: section_hdr_style
                role: A11yRole::Button
                a11y_label: EXP_WS_A11Y_SWITCH.to_string()
                on_click: on_toggle_switcher
                canvas {
                    style: section_chev_style
                    painter: paint_sec_chev
                }
                { ws_name_host }
                row {
                    style: switch_pill_style
                    text {
                        style: switch_pill_txt_style
                        { EXP_WS_BTN_SWITCH }
                    }
                }
            }
        };
        let hdr_hover_paint: PaintStyle = section_hdr_hover.get_paint();
        current_context().get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(section_header) {
                    let _: &mut SceneNode = node.set_hover_style(Some(hdr_hover_paint));
                }
            },
            (),
        );
        let switcher_bar: NodeId =
            mount_workspace_switcher_bar(&st_pane, switcher_open, live_tok, vsc);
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
            FlexDirection::Column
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
                { switcher_bar }
                { filter_bar }
                { top_hairline }
                { tree_scroll }
                { footer_hairline }
                { footer_bar }
            }
        };
        vec![inner_pane]
    };
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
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

/// Mounts the VS Code-style full-height read-only Code & Git Diff editor pane reused directly to the right of the File Tree on Desktop/Tablet and full-screen on Mobile.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` when mounted inside the Mobile direct full-screen view.
///
/// # Returns
///
/// - `NodeId` - Mounted full-height read-only code editor surface handle.
#[must_use]
pub fn mount_code_editor_surface(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_mobile: bool,
) -> NodeId {
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let mode_sig: Signal<CodeStageMode> = state.get_code_stage_mode();
    let diff_sig: Signal<Option<FileDiffPayload>> = state.get_latest_diff();
    let st_mode_btns: AgentClientState = state.clone();
    let build_mode_buttons = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let has_changes: bool = diff_sig
            .get()
            .as_ref()
            .is_some_and(|d: &FileDiffPayload| d.get_old_text() != d.get_new_text());
        if !has_changes {
            return Vec::new();
        }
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
    let st_close: AgentClientState = state.clone();
    let on_close = move |_: &UiEvent| {
        st_close.close_overlay(OverlayLayer::CodeViewer);
    };
    let close_size: f32 = if is_mobile {
        SHELL_ICON_BTN_SIZE_PX
    } else {
        SHELL_ICON_BTN_SM_PX
    };
    let close_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Close,
        EXP_BTN_CLOSE_MODAL,
        close_size,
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
            FontSize(12.5)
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
        Height(Length::Px(if is_mobile { 40.0 } else { 32.0 }))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Gap(SPACE_SM)
        Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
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
                { mode_seg }
                { close_btn }
            }
        }
    };
    let bar_divider: NodeId = EuvDivider::horizontal(init_tok).mount();
    let build_stage_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = use_live_tokens(init_tok);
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
    let body_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        Padding(Edges::all(0.0))
        Background(pal.get_background())
        Overflow::Hidden
    };
    let body_host: NodeId = view! {
        column {
            style: body_host_style
            bind_children: build_stage_body
        }
    };
    let surface_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
        Overflow::Hidden
    };
    view! {
        column {
            style: surface_style
            { header_bar }
            { bar_divider }
            { body_host }
        }
    }
}

/// Mounts the Mobile-only direct full-screen Code Viewer overlay with internal safe-area and keyboard clearance plus smooth vertical sheet transitions (Desktop/Tablet dock `mount_code_editor_surface` directly beside Chat).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Mobile direct full-screen code viewer portal handle.
#[must_use]
pub fn mount_code_viewer_modal(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mut ctx: Context = current_context();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let open: Signal<bool> = state.get_code_modal_open();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let kb_vis_sig: Signal<bool> = ctx.get_keyboard_visible();
    let kb_h_sig: Signal<f32> = ctx.get_keyboard_height();
    let vp_sig: Signal<Size> = use_viewport_size();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_bottom: f32 = effective_bottom_clearance(
        init_safe,
        kb_vis_sig.get_untracked(),
        kb_h_sig.get_untracked(),
    );
    let init_surface_pad: Edges = Edges::new(
        init_safe.get_top().max(0.0),
        init_safe.get_right().max(0.0),
        init_bottom,
        init_safe.get_left().max(0.0),
    );
    let surface: NodeId = mount_code_editor_surface(state, init_tok, true);
    let portal_style: Style = style! {
        Position::Fixed
        Inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
        Overflow::Hidden
        PointerEvents::None
        StopScrollPropagation(true)
        ZIndex(Z_INDEX_MODAL + 10)
        Display::None
    };
    let page_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        Padding(init_surface_pad)
        FlexDirection::Column
        Background(pal.get_background())
        Overflow::Hidden
    };
    let mut page_node: NodeId = NodeId::default();
    let backdrop: NodeId = view! {
        portal {
            style: portal_style
            column {
                node_ref: page_node
                style: page_style
                role: A11yRole::Dialog
                a11y_label: EXP_CODE_MODAL_A11Y.to_string()
                { surface }
            }
        }
    };
    attach_overlay_escape_handlers(&mut ctx, &[surface], state, OverlayLayer::CodeViewer);
    let prev_code_open: Cell<bool> = Cell::new(false);
    let prev_code_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
    let handle_open: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let handle_z: SceneHandle = ctx.get_scene().clone();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let st_z: AgentClientState = state.clone();
    let st_vis: AgentClientState = state.clone();
    let (modal_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect =
            EuvOverlayStack::bind_signal(open, EXP_CODE_MODAL_OVERLAY_NAME, Z_INDEX_MODAL);
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(init_tok);
            if prev_code_theme.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let bg: Color = live_tok.get_palette().get_background();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    for target_id in [backdrop, page_node].into_iter() {
                        if let Some(node) = tree.get_node_mut(target_id) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(bg));
                            tree.mark_dirty(target_id, DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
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
            let bottom: f32 = effective_bottom_clearance(safe, kb_vis_sig.get(), kb_h_sig.get());
            let next_pad: Edges = Edges::new(
                safe.get_top().max(0.0),
                safe.get_right().max(0.0),
                bottom,
                safe.get_left().max(0.0),
            );
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(page_node) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(page_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_mob: bool = AgentClientState::classify_viewport(vp_sig.get().get_width())
                == WorkspaceViewportMode::Mobile;
            let is_open: bool = is_mob && st_vis.is_layer_visible(OverlayLayer::CodeViewer);
            let stack_non_empty: bool = !st_vis.get_overlay_stack().get().is_empty();
            let was_open: bool = prev_code_open.replace(is_open);
            let reduced: bool = is_app_reduced_motion(&st_vis);
            if !is_open && stack_non_empty {
                handle_open.with_write(
                    |tree: &mut SceneTree| {
                        animate_fullscreen_sheet_exit(tree, backdrop, page_node, true);
                    },
                    (),
                );
                return;
            }
            if is_open == was_open {
                return;
            }
            handle_open.with_write(
                |tree: &mut SceneTree| {
                    if is_open {
                        animate_fullscreen_sheet_enter(tree, backdrop, page_node, reduced);
                    } else {
                        animate_fullscreen_sheet_exit(tree, backdrop, page_node, reduced);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            mark_theme_owned(tree, &[backdrop, page_node]);
            tree.attach_scope(backdrop, modal_scope);
        },
        (),
    );
    backdrop
}

/// Mounts the canonical right-anchored Files Explorer slide-over drawer for Mobile and Tablet viewports containing the 1:1 VS Code directory tree with internal safe-area padding, smooth directional slide animation, and swipe-right dismissal.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted canonical right slide-over drawer portal handle.
#[must_use]
pub fn mount_mobile_files_drawer(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let tree_body: NodeId = mount_code_tree_pane(state, init_tok);
    mount_slide_over_drawer(
        state,
        OverlayLayer::MobileFilesDrawer,
        DrawerSide::Right,
        (
            SHELL_DRAWER_FILES_TITLE,
            EXP_MOBILE_FILES_A11Y,
            EXP_MOBILE_FILES_OVERLAY_NAME,
        ),
        tree_body,
        init_tok,
    )
}
