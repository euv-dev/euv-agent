use super::*;

/// Registers every route in `AGENT_ROUTES` onto the shared `EuvRouter` exactly once.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
pub(crate) fn ensure_agent_routes_registered(state: &AgentClientState) {
    if state.get_router_ready().replace(true) {
        return;
    }
    let mut router: EuvRouter = state.get_router().clone();
    for spec in AGENT_ROUTES.iter() {
        let path: &'static str = spec.get_path();
        let st_clone: AgentClientState = state.clone();
        router = router.route_component(path, spec.get_label(), move |_: &EuvRouteMatch| {
            let tok: ThemeTokens = untracked(|| st_clone.get_theme().get_tokens().get());
            AgentPage::new(path, st_clone.clone(), tok)
        });
    }
    let _: EuvRouter = router;
}

/// Dispatches `route` to its canonical pure-component page builder.
///
/// # Arguments
///
/// - `&str` - Active route path.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page handle.
#[must_use]
pub(crate) fn mount_route_by_name(
    route: &str,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let builder: fn(&AgentClientState, ThemeTokens) -> NodeId = AGENT_ROUTES
        .iter()
        .find(|spec: &&AgentRouteSpec| spec.get_path() == route)
        .map(|spec: &AgentRouteSpec| spec.get_mount())
        .unwrap_or(mount_chat_page);
    builder(state, tokens)
}

/// Builds the ordered swipe route sequence prioritizing mobile bottom navigation tabs.
///
/// # Returns
///
/// - `Vec<String>` - Ordered route path list.
#[must_use]
pub(crate) fn agent_swipe_order() -> Vec<String> {
    let mut order: Vec<String> = MOBILE_BOTTOM_ROUTES
        .iter()
        .map(|path: &&str| (*path).to_string())
        .collect();
    for spec in AGENT_ROUTES.iter() {
        if !MOBILE_BOTTOM_ROUTES.contains(&spec.get_path()) {
            order.push(spec.get_path().to_string());
        }
    }
    order
}

/// Mounts the unified `OutlineSurface` topbar action strip (YOLO indicator button, Command Palette button, and Theme Light/Dark toggle).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` on Desktop topbar, `false` on compact Mobile header.
///
/// # Returns
///
/// - `NodeId` - Mounted topbar actions row handle.
#[must_use]
pub(crate) fn mount_shell_topbar_actions(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_desktop: bool,
) -> NodeId {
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
    let actions_style: Style = style! {
        FlexDirection::Row
        AlignItems::Center
        Gap(SPACE_XS)
    };
    if is_desktop {
        view! {
            row {
                style: actions_style
                { yolo_slot }
                { cmd_btn }
                { theme_btn }
            }
        }
    } else {
        view! {
            row {
                style: actions_style
                { yolo_slot }
                { theme_btn }
            }
        }
    }
}

/// Lazily mounts the global `EuvCommand` + `EuvModal` command palette on first activation.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvModal` handle with selection and theme-remap scopes attached.
#[must_use]
pub(crate) fn mount_agent_cmd_palette_modal(
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let cmd_open: Signal<bool> = state.get_cmd_palette_open();
    let cmd_query: Signal<String> = state.get_cmd_palette_query();
    let mut items: Vec<String> = AGENT_ROUTES
        .iter()
        .map(|spec: &AgentRouteSpec| format!("{} ({})", spec.get_label(), spec.get_section()))
        .collect();
    items.push(SHELL_CMD_TOGGLE_YOLO.to_string());
    items.push(SHELL_CMD_TOGGLE_THEME.to_string());
    let selected: Signal<Option<usize>> = Signal::new(None);
    let route_sig: Signal<String> = state.get_route();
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
    let route_count: usize = AGENT_ROUTES.len();
    let (cmd_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if let Some(idx) = selected.get() {
                if let Some(spec) = AGENT_ROUTES.get(idx) {
                    let _: bool = route_sig.set_if_changed(spec.get_path().to_string());
                    request_shell_chrome_reveal();
                } else if idx == route_count {
                    st_sel.toggle_yolo(None);
                } else {
                    st_sel.toggle_theme_mode();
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
    let ctx: Context = current_context();
    let theme_sig: Memo<ThemeTokens> = state.get_theme().get_tokens();
    let prev_tok: Rc<Cell<ThemeTokens>> = Rc::new(Cell::new(tokens));
    let theme_ctx: Context = ctx.clone();
    let (theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_tok: ThemeTokens = theme_sig.get();
            let old_tok: ThemeTokens = prev_tok.replace(next_tok);
            if old_tok == next_tok {
                return;
            }
            theme_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    remap_subtree_theme_in_place(tree, modal, old_tok, next_tok);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(modal, cmd_scope);
            tree.attach_scope(modal, theme_scope);
        },
        (),
    );
    modal
}

/// Mounts the complete cross-platform Desktop + Mobile `EuvAppShell` root tree with live theme syncing, safe-area awareness, and lazy overlays.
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
    ensure_agent_routes_registered(state);
    let tokens: ThemeTokens = untracked(|| state.get_theme().get_tokens().get());
    let sidebar_node: NodeId = view! {
        EuvSidebarNav {
            items: AgentClientState::nav_items()
            active_route: state.get_route()
            tokens: tokens
        }
    };
    let bottom_items: Vec<EuvNavItem> = vec![
        EuvNavItem::new(ROUTE_CHAT.to_string(), NAV_LABEL_CHAT.to_string()).section(BNAV_ICON_CHAT),
        EuvNavItem::new(ROUTE_EXPLORER.to_string(), NAV_LABEL_EXPLORER.to_string())
            .section(BNAV_ICON_EXPLORER),
        EuvNavItem::new(ROUTE_TERMINAL.to_string(), NAV_LABEL_TERMINAL.to_string())
            .section(BNAV_ICON_TERMINAL),
        EuvNavItem::new(ROUTE_SWARM.to_string(), NAV_LABEL_SWARM.to_string())
            .section(BNAV_ICON_SWARM),
        EuvNavItem::new(
            ROUTE_PROGRESSIVE.to_string(),
            NAV_LABEL_PROGRESSIVE.to_string(),
        )
        .section(BNAV_ICON_PROGRESSIVE),
    ];
    let bottom_nav: NodeId = view! {
        EuvBottomNav {
            items: bottom_items
            active_route: state.get_route()
            tokens: tokens
        }
    };
    let swipe_order: Vec<String> = agent_swipe_order();
    let router: EuvRouter = state.get_router().clone();
    let route_sig: Signal<String> = state.get_route();
    let initial_path: String = route_sig.get_untracked();
    if router.get_current_path().get_untracked() != initial_path {
        router.replace(&initial_path);
    }
    let breadcrumb_sig: Signal<String> =
        Signal::new(AgentClientState::breadcrumb_for_route(&initial_path));
    let page_pad_sig: Signal<Edges> = Signal::new(Edges::all(SPACE_LG));
    let router_sync_in: EuvRouter = router.clone();
    let router_path_sig: Signal<String> = router.get_current_path();
    let reduced_motion_sig: Signal<bool> = state.get_reduced_motion();
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let target: String = route_sig.get();
            if router_sync_in.get_current_path().get_untracked() != target {
                router_sync_in.push(&target);
            }
            let _: bool =
                breadcrumb_sig.set_if_changed(AgentClientState::breadcrumb_for_route(&target));
        });
        let _: Effect = Effect::new(move || {
            set_reduced_motion(reduced_motion_sig.get());
        });
        Effect::new(move || {
            let rp: String = router_path_sig.get();
            if route_sig.get_untracked() != rp {
                let _: bool = route_sig.set_if_changed(rp);
            }
        })
    });
    let outlet_state: AgentClientState = state.clone();
    let page_node: NodeId = router
        .outlet(move |matched: &EuvRouteMatch| {
            let tok: ThemeTokens = untracked(|| outlet_state.get_theme().get_tokens().get());
            mount_route_by_name(matched.get_path(), &outlet_state, tok)
        })
        .with_theme(state.get_theme().clone())
        .with_page_padding(page_pad_sig)
        .with_route_order(swipe_order.clone())
        .with_double_back_exit(true)
        .mount();
    let top_actions: NodeId = mount_shell_topbar_actions(state, tokens, true);
    let mobile_actions: NodeId = mount_shell_topbar_actions(state, tokens, false);
    let brand_route: Signal<String> = state.get_route();
    let on_brand = move |_: &UiEvent| {
        let _: bool = brand_route.set_if_changed(ROUTE_CHAT.to_string());
        request_shell_chrome_reveal();
    };
    let shell_node: NodeId = view! {
        EuvAppShell {
            brand: APP_BRAND_NAME.to_string()
            sidebar: sidebar_node
            main_content: page_node
            tokens: tokens
            theme: state.get_theme().clone()
            page_padding: page_pad_sig
            route: state.get_route()
            breadcrumb: breadcrumb_sig
            on_brand_click: on_brand
            top_bar_actions: top_actions
            mobile_header_actions: mobile_actions
            bottom_nav: bottom_nav
            swipe_routes: swipe_order
            swipe_routes_enabled: state.get_swipe_routing()
            show_fps: true
            show_fps_signal: state.get_show_fps_hud()
            auto_hide_chrome_on_scroll: true
            auto_hide_chrome_signal: state.get_auto_hide_chrome()
        }
    };
    let cmd_slot_style: Style = style! {
        Position::Absolute
        Width(Length::Px(0.0))
        Height(Length::Px(0.0))
    };
    let cmd_slot: NodeId = view! {
        column {
            style: cmd_slot_style
        }
    };
    let cmd_open: Signal<bool> = state.get_cmd_palette_open();
    let cmd_mounted: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let cmd_state: AgentClientState = state.clone();
    let ctx: Context = current_context();
    let cmd_ctx: Context = ctx.clone();
    let (cmd_lazy_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if !cmd_open.get() || cmd_mounted.get() {
                return;
            }
            cmd_mounted.set(true);
            let live_tok: ThemeTokens = untracked(|| cmd_state.get_theme().get_tokens().get());
            let modal_node: NodeId = with_context(cmd_ctx.clone(), || {
                mount_agent_cmd_palette_modal(&cmd_state, live_tok)
            });
            cmd_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let dirty: u16 = DIRTY_CHILDREN + DIRTY_LAYOUT + DIRTY_PAINT;
                    tree.append_child(cmd_slot, modal_node);
                    tree.mark_dirty(cmd_slot, dirty);
                },
                (),
            );
        })
    });
    let root_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
    };
    let root_node: NodeId = view! {
        column {
            style: root_style
            { shell_node }
            { cmd_slot }
        }
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(page_node, sync_scope);
            tree.attach_scope(cmd_slot, cmd_lazy_scope);
        },
        (),
    );
    root_node
}
