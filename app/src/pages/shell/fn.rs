use super::*;

/// Attaches an in-place live theme remapping scope to `target_node` so Light/Dark and all 17 schemes update instantaneously.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `NodeId` - Root node of the subtree to keep theme-synchronized.
/// - `ThemeTokens` - Initial tokens used when mounting `target_node`.
pub(crate) fn attach_live_theme_remap(
    state: &AgentClientState,
    target_node: NodeId,
    initial_tokens: ThemeTokens,
) {
    let ctx: Context = current_context();
    let theme_sig: Memo<ThemeTokens> = state.get_theme().get_tokens();
    let prev_tok: Rc<Cell<ThemeTokens>> = Rc::new(Cell::new(initial_tokens));
    let remap_ctx: Context = ctx.clone();
    let (theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_tok: ThemeTokens = theme_sig.get();
            let old_tok: ThemeTokens = prev_tok.replace(next_tok);
            if old_tok == next_tok {
                return;
            }
            remap_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    remap_subtree_theme_in_place(tree, target_node, old_tok, next_tok);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(target_node, theme_scope);
        },
        (),
    );
}

/// Mounts the unified Codex-style top header bar adapting cleanly to `Desktop`, `Tablet`, and `Mobile` viewports.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `WorkspaceViewportMode` - Active responsive breakpoint tier.
/// - `f32` - Top OS safe-area inset in logical pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted header bar handle.
#[must_use]
pub(crate) fn mount_workspace_header(
    state: &AgentClientState,
    tokens: ThemeTokens,
    vp_mode: WorkspaceViewportMode,
    safe_top: f32,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let brand_style: Style = style! {
        FontSize(geo.get_font_heading())
        FontWeight::Bold
        TextColor(pal.get_foreground())
    };
    let brand_node: NodeId = view! {
        text {
            style: brand_style
            { APP_BRAND_NAME }
        }
    };
    let zero_badge: NodeId = view! {
        EuvBadge {
            label: SHELL_BADGE_ZERO_BUILTINS.to_string()
            tone: EuvTone::Success
            tokens: tokens
        }
    };
    let st_left_toggle: AgentClientState = state.clone();
    let on_left_toggle = move |_: &UiEvent| match vp_mode {
        WorkspaceViewportMode::Desktop => {
            let cur: bool = st_left_toggle.get_left_pane_open().get_untracked();
            let _: bool = st_left_toggle.get_left_pane_open().set_if_changed(!cur);
        }
        WorkspaceViewportMode::Tablet => {
            let cur: bool = st_left_toggle
                .get_tablet_history_drawer_open()
                .get_untracked();
            let _: bool = st_left_toggle
                .get_tablet_history_drawer_open()
                .set_if_changed(!cur);
        }
        WorkspaceViewportMode::Mobile => {
            st_left_toggle.select_mobile_tab(MOBILE_TAB_HISTORY);
        }
    };
    let history_btn: NodeId = view! {
        EuvButton {
            label: SHELL_BTN_HISTORY.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_left_toggle
        }
    };
    let st_yolo: AgentClientState = state.clone();
    let perm_sig: Signal<PermissionPolicy> = state.get_permission_policy();
    let build_yolo_slot = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let is_yolo: bool = perm_sig.get().get_mode().is_yolo();
        let st_click: AgentClientState = st_yolo.clone();
        let on_yolo_click = move |_: &UiEvent| {
            st_click.toggle_yolo(None);
        };
        let label: String = if is_yolo {
            SHELL_BTN_YOLO_ON.to_string()
        } else {
            SHELL_BTN_YOLO_OFF.to_string()
        };
        let btn: NodeId = if is_yolo {
            view! {
                EuvButton {
                    label: label
                    tokens: live_tok
                    destructive()
                    small()
                    on_click: on_yolo_click
                }
            }
        } else {
            view! {
                EuvButton {
                    label: label
                    tokens: live_tok
                    outline()
                    small()
                    on_click: on_yolo_click
                }
            }
        };
        vec![btn]
    };
    let slot_row_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let yolo_slot: NodeId = view! {
        row {
            style: slot_row_style
            bind_children: build_yolo_slot
        }
    };
    let models_open: Signal<bool> = state.get_models_modal_open();
    let active_model_sig: Signal<String> = state.get_active_model();
    let build_model_btn_slot = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let cur_model: String = active_model_sig.get();
        let label: String = if cur_model == MODEL_UNCONFIGURED_LABEL || cur_model.is_empty() {
            SHELL_BTN_MODELS.to_string()
        } else {
            cur_model.chars().take(18).collect()
        };
        let open_sig: Signal<bool> = models_open;
        let on_models_click = move |_: &UiEvent| {
            let _: bool = open_sig.set_if_changed(true);
        };
        let btn: NodeId = view! {
            EuvButton {
                label: label
                tokens: live_tok
                outline()
                small()
                on_click: on_models_click
            }
        };
        vec![btn]
    };
    let model_slot_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
    };
    let model_btn_slot: NodeId = view! {
        row {
            style: model_slot_style
            bind_children: build_model_btn_slot
        }
    };
    let cmd_open: Signal<bool> = state.get_cmd_palette_open();
    let on_cmd = move |_: &UiEvent| {
        let _: bool = cmd_open.set_if_changed(true);
    };
    let cmd_btn: NodeId = view! {
        EuvButton {
            label: SHELL_BTN_CMD.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_cmd
        }
    };
    let settings_open: Signal<bool> = state.get_settings_modal_open();
    let on_settings = move |_: &UiEvent| {
        let _: bool = settings_open.set_if_changed(true);
    };
    let settings_btn: NodeId = view! {
        EuvButton {
            label: SHELL_BTN_SETTINGS.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_settings
        }
    };
    let st_theme: AgentClientState = state.clone();
    let on_theme = move |_: &UiEvent| {
        st_theme.toggle_theme_mode();
    };
    let theme_btn: NodeId = view! {
        EuvButton {
            label: SHELL_BTN_THEME.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_theme
        }
    };
    let right_open_sig: Signal<bool> = state.get_right_pane_open();
    let on_right_toggle = move |_: &UiEvent| {
        let cur: bool = right_open_sig.get_untracked();
        let _: bool = right_open_sig.set_if_changed(!cur);
    };
    let files_btn: NodeId = view! {
        EuvButton {
            label: SHELL_BTN_FILES.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_right_toggle
        }
    };
    let left_group_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_SM)
    };
    let right_group_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let top_pad: f32 = safe_top.max(0.0) + SPACE_XS;
    let header_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Padding(Edges::new(top_pad, SPACE_MD, SPACE_XS, SPACE_MD))
        Background(pal.get_card())
        FlexShrink(0.0)
    };
    let header_row: NodeId = match vp_mode {
        WorkspaceViewportMode::Desktop => {
            view! {
                row {
                    style: header_style
                    row {
                        style: left_group_style
                        { history_btn }
                        { brand_node }
                        { zero_badge }
                    }
                    row {
                        style: right_group_style
                        { model_btn_slot }
                        { yolo_slot }
                        { cmd_btn }
                        { settings_btn }
                        { theme_btn }
                        { files_btn }
                    }
                }
            }
        }
        WorkspaceViewportMode::Tablet => {
            view! {
                row {
                    style: header_style
                    row {
                        style: left_group_style
                        { history_btn }
                        { brand_node }
                    }
                    row {
                        style: right_group_style
                        { model_btn_slot }
                        { yolo_slot }
                        { settings_btn }
                        { theme_btn }
                        { files_btn }
                    }
                }
            }
        }
        WorkspaceViewportMode::Mobile => {
            view! {
                row {
                    style: header_style
                    row {
                        style: left_group_style
                        { brand_node }
                    }
                    row {
                        style: right_group_style
                        { model_btn_slot }
                        { yolo_slot }
                        { settings_btn }
                        { theme_btn }
                    }
                }
            }
        }
    };
    let bottom_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        FlexShrink(0.0)
    };
    view! {
        column {
            style: wrap_style
            { header_row }
            { bottom_divider }
        }
    }
}

/// Mounts the unified Center Stage combining Chat, Code Viewer/Editor, Terminal/YOLO, Swarm, and Progressive Rules inside one page.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` on compact viewports.
///
/// # Returns
///
/// - `NodeId` - Mounted center stage column handle.
#[must_use]
pub(crate) fn mount_center_stage(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let center_sig: Signal<WorkspaceCenterView> = state.get_center_view();
    let tab_idx: Signal<usize> = Signal::new(match center_sig.get_untracked() {
        WorkspaceCenterView::Chat => 0,
        WorkspaceCenterView::Code => 1,
        WorkspaceCenterView::Terminal => 2,
        WorkspaceCenterView::Swarm => 3,
        WorkspaceCenterView::Skills => 4,
    });
    let tab_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                TAB_LABEL_CHAT.to_string(),
                TAB_LABEL_CODE.to_string(),
                TAB_LABEL_TERMINAL.to_string(),
                TAB_LABEL_SWARM.to_string(),
                TAB_LABEL_SKILLS.to_string(),
            ]
            selected: tab_idx
            tokens: tokens
        }
    };
    let st_sync: AgentClientState = state.clone();
    let (tab_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let ext_idx: usize = match center_sig.get() {
                WorkspaceCenterView::Chat => 0,
                WorkspaceCenterView::Code => 1,
                WorkspaceCenterView::Terminal => 2,
                WorkspaceCenterView::Swarm => 3,
                WorkspaceCenterView::Skills => 4,
            };
            let _: bool = tab_idx.set_if_changed(ext_idx);
        });
        Effect::new(move || {
            let next_view: WorkspaceCenterView = match tab_idx.get() {
                1 => WorkspaceCenterView::Code,
                2 => WorkspaceCenterView::Terminal,
                3 => WorkspaceCenterView::Swarm,
                4 => WorkspaceCenterView::Skills,
                _ => WorkspaceCenterView::Chat,
            };
            if st_sync.get_center_view().get_untracked() != next_view {
                st_sync.switch_center_view(next_view);
            }
        })
    });
    let strip_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::SpaceBetween
        Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM))
        Background(pal.get_background())
        FlexShrink(0.0)
    };
    let top_strip: NodeId = view! {
        row {
            style: strip_style
            { tab_seg }
        }
    };
    let strip_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let st_body: AgentClientState = state.clone();
    let build_center_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let active: WorkspaceCenterView = center_sig.get();
        let child: NodeId = match active {
            WorkspaceCenterView::Chat => mount_chat_panel(&st_body, live_tok, is_compact),
            WorkspaceCenterView::Code => mount_code_viewer_panel(&st_body, live_tok),
            WorkspaceCenterView::Terminal => mount_terminal_panel(&st_body, live_tok),
            WorkspaceCenterView::Swarm => mount_swarm_panel(&st_body, live_tok),
            WorkspaceCenterView::Skills => mount_progressive_panel(&st_body, live_tok),
        };
        vec![child]
    };
    let body_host_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
    };
    let body_host: NodeId = view! {
        column {
            style: body_host_style
            bind_children: build_center_body
        }
    };
    let stage_style: Style = style! {
        FlexGrow(1.0)
        MinWidth(Length::Px(0.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
    };
    let stage_node: NodeId = view! {
        column {
            style: stage_style
            { top_strip }
            { strip_divider }
            { body_host }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(stage_node, tab_scope);
        },
        (),
    );
    stage_node
}

/// Mounts the compact Mobile Tools container switching cleanly among Terminal, Swarm, and Progressive Rules.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted mobile tools container handle.
#[must_use]
pub(crate) fn mount_mobile_tools_stage(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let center_sig: Signal<WorkspaceCenterView> = state.get_center_view();
    let tool_idx: Signal<usize> = Signal::new(match center_sig.get_untracked() {
        WorkspaceCenterView::Swarm => 1,
        WorkspaceCenterView::Skills => 2,
        _ => 0,
    });
    let tool_seg: NodeId = view! {
        EuvSegmented {
            options: vec![
                TAB_LABEL_TERMINAL.to_string(),
                TAB_LABEL_SWARM.to_string(),
                TAB_LABEL_SKILLS.to_string(),
            ]
            selected: tool_idx
            tokens: tokens
        }
    };
    let (tool_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_view: WorkspaceCenterView = match tool_idx.get() {
                1 => WorkspaceCenterView::Swarm,
                2 => WorkspaceCenterView::Skills,
                _ => WorkspaceCenterView::Terminal,
            };
            let _: bool = center_sig.set_if_changed(next_view);
        })
    });
    let st_body: AgentClientState = state.clone();
    let build_tool_body = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let child: NodeId = match center_sig.get() {
            WorkspaceCenterView::Swarm => mount_swarm_panel(&st_body, live_tok),
            WorkspaceCenterView::Skills => mount_progressive_panel(&st_body, live_tok),
            _ => mount_terminal_panel(&st_body, live_tok),
        };
        vec![child]
    };
    let seg_wrap_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM))
        FlexShrink(0.0)
    };
    let seg_divider: NodeId = EuvDivider::horizontal(tokens).mount();
    let body_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
    };
    let outer_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
    };
    let container: NodeId = view! {
        column {
            style: outer_style
            row {
                style: seg_wrap_style
                { tool_seg }
            }
            { seg_divider }
            column {
                style: body_style
                bind_children: build_tool_body
            }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(container, tool_scope);
        },
        (),
    );
    container
}

/// Lazily mounts the global `EuvCommand` + `EuvModal` command palette on first open.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted command palette modal handle.
#[must_use]
pub(crate) fn mount_agent_cmd_palette_modal(
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let cmd_open: Signal<bool> = state.get_cmd_palette_open();
    let cmd_query: Signal<String> = state.get_cmd_palette_query();
    let items: Vec<String> = vec![
        SHELL_CMD_NEW_THREAD.to_string(),
        SHELL_CMD_OPEN_MODELS.to_string(),
        SHELL_CMD_VIEW_CHAT.to_string(),
        SHELL_CMD_VIEW_CODE.to_string(),
        SHELL_CMD_VIEW_TERMINAL.to_string(),
        SHELL_CMD_VIEW_SWARM.to_string(),
        SHELL_CMD_VIEW_SKILLS.to_string(),
        SHELL_CMD_OPEN_CLONE.to_string(),
        SHELL_CMD_OPEN_SETTINGS.to_string(),
        SHELL_CMD_TOGGLE_YOLO.to_string(),
        SHELL_CMD_TOGGLE_THEME.to_string(),
    ];
    let selected: Signal<Option<usize>> = Signal::new(None);
    let st_sel: AgentClientState = state.clone();
    let cmd_list: NodeId = view! {
        EuvCommand {
            items: items
            selected: selected
            tokens: tokens
            query: cmd_query
            placeholder: SHELL_CMD_PLACEHOLDER
            frameless: true
        }
    };
    let (cmd_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if let Some(idx) = selected.get() {
                match idx {
                    0 => {
                        let _: String = st_sel.create_new_thread();
                    }
                    1 => {
                        let _: bool = st_sel.get_models_modal_open().set_if_changed(true);
                    }
                    2 => st_sel.switch_center_view(WorkspaceCenterView::Chat),
                    3 => st_sel.switch_center_view(WorkspaceCenterView::Code),
                    4 => st_sel.switch_center_view(WorkspaceCenterView::Terminal),
                    5 => st_sel.switch_center_view(WorkspaceCenterView::Swarm),
                    6 => st_sel.switch_center_view(WorkspaceCenterView::Skills),
                    7 => {
                        let _: bool = st_sel.get_clone_modal_open().set_if_changed(true);
                    }
                    8 => {
                        let _: bool = st_sel.get_settings_modal_open().set_if_changed(true);
                    }
                    9 => st_sel.toggle_yolo(None),
                    _ => st_sel.toggle_theme_mode(),
                }
                let _: bool = selected.set_if_changed(None);
                let _: bool = cmd_open.set_if_changed(false);
            }
        })
    });
    let modal: NodeId = view! {
        EuvModal {
            open: cmd_open
            title: SHELL_CMD_MODAL_TITLE.to_string()
            body: cmd_list
            tokens: tokens
        }
    };
    attach_live_theme_remap(state, modal, tokens);
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(modal, cmd_scope);
        },
        (),
    );
    modal
}

/// Attaches a zero-cost lazy portal slot that mounts `build_overlay` only when `open_sig` first becomes `true`.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<bool>` - Reactive open signal for the overlay.
/// - `BuildFn` - Factory constructing the overlay modal or drawer node on first activation.
///
/// # Returns
///
/// - `NodeId` - Hidden zero-size anchor slot holding the lazily mounted overlay.
#[must_use]
pub(crate) fn mount_lazy_overlay_slot<BuildFn>(
    state: &AgentClientState,
    open_sig: Signal<bool>,
    build_overlay: BuildFn,
) -> NodeId
where
    BuildFn: Fn(&AgentClientState, ThemeTokens) -> NodeId + 'static,
{
    let slot_style: Style = style! {
        Position::Absolute
        Width(Length::Px(0.0))
        Height(Length::Px(0.0))
    };
    let slot: NodeId = view! {
        column {
            style: slot_style
        }
    };
    let mounted: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let st_clone: AgentClientState = state.clone();
    let ctx: Context = current_context();
    let ov_ctx: Context = ctx.clone();
    let (lazy_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if !open_sig.get() || mounted.get() {
                return;
            }
            mounted.set(true);
            let live_tok: ThemeTokens = untracked(|| st_clone.get_theme().get_tokens().get());
            let overlay_node: NodeId =
                with_context(ov_ctx.clone(), || build_overlay(&st_clone, live_tok));
            ov_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let dirty: u16 = DIRTY_CHILDREN + DIRTY_LAYOUT + DIRTY_PAINT;
                    tree.append_child(slot, overlay_node);
                    tree.mark_dirty(slot, dirty);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(slot, lazy_scope);
        },
        (),
    );
    slot
}

/// Mounts the complete single-page Codex-style responsive workspace root adapting across Desktop, Tablet, and Mobile viewports.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `NodeId` - Root scene node handle.
#[must_use]
pub fn mount_agent_root(state: &AgentClientState) -> NodeId {
    provide_theme(state.get_theme().clone());
    let tokens: ThemeTokens = untracked(|| state.get_theme().get_tokens().get());
    let pal: ThemePalette = tokens.get_palette();
    let vp_sig: Signal<Size> = use_viewport_size();
    let (safe_area_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let reduced_motion_sig: Signal<bool> = state.get_reduced_motion();
    let mobile_nav_sig: Signal<String> = state.get_mobile_nav_key();
    let st_nav_watch: AgentClientState = state.clone();
    let (global_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            set_reduced_motion(reduced_motion_sig.get());
        });
        Effect::new(move || {
            let tab_key: String = mobile_nav_sig.get();
            st_nav_watch.select_mobile_tab(&tab_key);
        })
    });
    let st_shell: AgentClientState = state.clone();
    let left_open_sig: Signal<bool> = state.get_left_pane_open();
    let right_open_sig: Signal<bool> = state.get_right_pane_open();
    let mobile_pane_sig: Signal<MobileWorkspacePane> = state.get_mobile_pane();
    let build_responsive_workspace = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let vp: Size = vp_sig.get();
        let safe: SafeAreaInsets = safe_area_sig.get();
        let vp_mode: WorkspaceViewportMode = AgentClientState::classify_viewport(vp.get_width());
        let header: NodeId = mount_workspace_header(&st_shell, live_tok, vp_mode, safe.get_top());
        match vp_mode {
            WorkspaceViewportMode::Desktop => {
                let show_left: bool = left_open_sig.get();
                let show_right: bool = right_open_sig.get();
                let body_row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexGrow(1.0)
                    MinHeight(Length::Px(0.0))
                    FlexDirection::Row
                };
                let body_row: NodeId = view! {
                    row {
                        style: body_row_style
                    }
                };
                let left_nodes: Option<(NodeId, NodeId)> = if show_left {
                    let left_wrap_style: Style = style! {
                        Width(Length::Px(LEFT_HISTORY_WIDTH_PX))
                        Height(Length::Percent(100.0))
                        FlexShrink(0.0)
                    };
                    let inner: NodeId = mount_history_pane(&st_shell, live_tok);
                    let wrap: NodeId = view! {
                        column {
                            style: left_wrap_style
                            { inner }
                        }
                    };
                    let divider: NodeId = EuvDivider::vertical(live_tok).mount();
                    Some((wrap, divider))
                } else {
                    None
                };
                let center_node: NodeId = mount_center_stage(&st_shell, live_tok, false);
                let right_nodes: Option<(NodeId, NodeId)> = if show_right {
                    let right_wrap_style: Style = style! {
                        Width(Length::Px(RIGHT_TREE_WIDTH_DESKTOP_PX))
                        Height(Length::Percent(100.0))
                        FlexShrink(0.0)
                    };
                    let inner: NodeId = mount_code_tree_pane(&st_shell, live_tok);
                    let wrap: NodeId = view! {
                        column {
                            style: right_wrap_style
                            { inner }
                        }
                    };
                    let divider: NodeId = EuvDivider::vertical(live_tok).mount();
                    Some((divider, wrap))
                } else {
                    None
                };
                let ctx: Context = current_context();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some((left_n, left_div)) = left_nodes {
                            tree.append_child(body_row, left_n);
                            tree.append_child(body_row, left_div);
                        }
                        tree.append_child(body_row, center_node);
                        if let Some((right_div, right_n)) = right_nodes {
                            tree.append_child(body_row, right_div);
                            tree.append_child(body_row, right_n);
                        }
                    },
                    (),
                );
                vec![header, body_row]
            }
            WorkspaceViewportMode::Tablet => {
                let show_right: bool = right_open_sig.get();
                let body_row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexGrow(1.0)
                    MinHeight(Length::Px(0.0))
                    FlexDirection::Row
                };
                let body_row: NodeId = view! {
                    row {
                        style: body_row_style
                    }
                };
                let center_node: NodeId = mount_center_stage(&st_shell, live_tok, false);
                let right_nodes: Option<(NodeId, NodeId)> = if show_right {
                    let right_wrap_style: Style = style! {
                        Width(Length::Px(RIGHT_TREE_WIDTH_TABLET_PX))
                        Height(Length::Percent(100.0))
                        FlexShrink(0.0)
                    };
                    let inner: NodeId = mount_code_tree_pane(&st_shell, live_tok);
                    let wrap: NodeId = view! {
                        column {
                            style: right_wrap_style
                            { inner }
                        }
                    };
                    let divider: NodeId = EuvDivider::vertical(live_tok).mount();
                    Some((divider, wrap))
                } else {
                    None
                };
                let ctx: Context = current_context();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.append_child(body_row, center_node);
                        if let Some((right_div, right_n)) = right_nodes {
                            tree.append_child(body_row, right_div);
                            tree.append_child(body_row, right_n);
                        }
                    },
                    (),
                );
                vec![header, body_row]
            }
            WorkspaceViewportMode::Mobile => {
                let st_m: AgentClientState = st_shell.clone();
                let build_mobile_body = move || -> Vec<NodeId> {
                    let cur_tok: ThemeTokens = live_tokens_untracked(live_tok);
                    let child: NodeId = match mobile_pane_sig.get() {
                        MobileWorkspacePane::History => mount_history_pane(&st_m, cur_tok),
                        MobileWorkspacePane::Chat => mount_chat_panel(&st_m, cur_tok, true),
                        MobileWorkspacePane::Files => mount_code_tree_pane(&st_m, cur_tok),
                        MobileWorkspacePane::Code => mount_code_viewer_panel(&st_m, cur_tok),
                        MobileWorkspacePane::Tools => mount_mobile_tools_stage(&st_m, cur_tok),
                    };
                    vec![child]
                };
                let mobile_body_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexGrow(1.0)
                    MinHeight(Length::Px(0.0))
                    FlexDirection::Column
                };
                let mobile_body: NodeId = view! {
                    column {
                        style: mobile_body_style
                        bind_children: build_mobile_body
                    }
                };
                let bottom_items: Vec<EuvNavItem> = vec![
                    EuvNavItem::new(
                        MOBILE_TAB_HISTORY.to_string(),
                        MOBILE_LABEL_HISTORY.to_string(),
                    )
                    .section(MOBILE_ICON_HISTORY),
                    EuvNavItem::new(MOBILE_TAB_CHAT.to_string(), MOBILE_LABEL_CHAT.to_string())
                        .section(MOBILE_ICON_CHAT),
                    EuvNavItem::new(MOBILE_TAB_FILES.to_string(), MOBILE_LABEL_FILES.to_string())
                        .section(MOBILE_ICON_FILES),
                    EuvNavItem::new(MOBILE_TAB_CODE.to_string(), MOBILE_LABEL_CODE.to_string())
                        .section(MOBILE_ICON_CODE),
                    EuvNavItem::new(MOBILE_TAB_TOOLS.to_string(), MOBILE_LABEL_TOOLS.to_string())
                        .section(MOBILE_ICON_TOOLS),
                ];
                let bottom_nav: NodeId = view! {
                    EuvBottomNav {
                        items: bottom_items
                        active_route: st_shell.get_mobile_nav_key()
                        tokens: live_tok
                    }
                };
                let bottom_nav_box_style: Style = style! {
                    Width(Length::Percent(100.0))
                    Height(Length::Px(56.0))
                    FlexShrink(0.0)
                };
                let bottom_nav_box: NodeId = view! {
                    row {
                        style: bottom_nav_box_style
                        { bottom_nav }
                    }
                };
                let bottom_divider: NodeId = EuvDivider::horizontal(live_tok).mount();
                let bot_pad: f32 = safe.get_bottom().max(0.0) + SPACE_XS;
                let bottom_wrap_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexDirection::Column
                    Padding(Edges::new(SPACE_XS, SPACE_SM, bot_pad, SPACE_SM))
                    Background(lp.get_card())
                    FlexShrink(0.0)
                };
                let bottom_outer_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FlexDirection::Column
                    FlexShrink(0.0)
                };
                let bottom_bar: NodeId = view! {
                    column {
                        style: bottom_outer_style
                        { bottom_divider }
                        column {
                            style: bottom_wrap_style
                            { bottom_nav_box }
                        }
                    }
                };
                vec![header, mobile_body, bottom_bar]
            }
        }
    };
    let workspace_col_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
    };
    let workspace_shell: NodeId = view! {
        column {
            style: workspace_col_style
            bind_children: build_responsive_workspace
        }
    };
    let cmd_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_cmd_palette_open(),
        mount_agent_cmd_palette_modal,
    );
    let clone_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_clone_modal_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let body: NodeId = mount_clone_modal_body(st, tok);
            let modal: NodeId = view! {
                EuvModal {
                    open: st.get_clone_modal_open()
                    title: EXP_CLONE_MODAL_TITLE.to_string()
                    body: body
                    tokens: tok
                }
            };
            attach_live_theme_remap(st, modal, tok);
            modal
        },
    );
    let settings_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_settings_modal_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let body: NodeId = mount_settings_modal_body(st, tok);
            let modal: NodeId = view! {
                EuvModal {
                    open: st.get_settings_modal_open()
                    title: SHELL_MODAL_SETTINGS_TITLE.to_string()
                    body: body
                    tokens: tok
                }
            };
            attach_live_theme_remap(st, modal, tok);
            modal
        },
    );
    let tablet_history_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_tablet_history_drawer_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let body: NodeId = mount_history_pane(st, tok);
            let drawer: NodeId = view! {
                EuvDrawer {
                    open: st.get_tablet_history_drawer_open()
                    title: SHELL_DRAWER_HISTORY_TITLE.to_string()
                    body: body
                    tokens: tok
                }
            };
            attach_live_theme_remap(st, drawer, tok);
            drawer
        },
    );
    let models_slot: NodeId = mount_lazy_overlay_slot(
        state,
        state.get_models_modal_open(),
        |st: &AgentClientState, tok: ThemeTokens| {
            let body: NodeId = mount_models_modal_body(st, tok);
            let modal: NodeId = view! {
                EuvModal {
                    open: st.get_models_modal_open()
                    title: MOD_MODAL_TITLE.to_string()
                    body: body
                    tokens: tok
                }
            };
            attach_live_theme_remap(st, modal, tok);
            modal
        },
    );
    let root_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        Background(pal.get_background())
    };
    let root_node: NodeId = view! {
        column {
            style: root_style
            { workspace_shell }
            { cmd_slot }
            { clone_slot }
            { settings_slot }
            { tablet_history_slot }
            { models_slot }
        }
    };
    attach_live_theme_remap(state, root_node, tokens);
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root_node, global_scope);
        },
        (),
    );
    root_node
}
