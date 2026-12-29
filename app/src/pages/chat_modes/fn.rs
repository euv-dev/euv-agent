use super::*;

/// Attaches a hover [`PaintStyle`] preserving exact idle border and corner radius to `node_id`.
///
/// # Arguments
///
/// - `NodeId` - Target mounted scene node handle.
/// - `PaintStyle` - Hover paint matching idle radius and border.
fn attach_chat_mode_hover_paint(node_id: NodeId, hover_paint: PaintStyle) {
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(node_id) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
}

/// Marks `root` and every descendant node inside `tree` as reactively theme-owned for live Dark/Light switching.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active retained scene tree.
/// - `NodeId` - Subtree root node handle.
fn mark_chat_mode_subtree_theme_owned(tree: &mut SceneTree, root: NodeId) {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        tree.set_theme_owned(nid, true);
        for child in tree.children_iter(nid) {
            stack.push(child);
        }
    }
}

/// Marks every mounted node subtree in `nodes` as reactively theme-owned inside the active scene tree.
///
/// # Arguments
///
/// - `&[NodeId]` - Mounted subtree root node handles.
fn mark_chat_mode_nodes_theme_owned(nodes: &[NodeId]) {
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for &nid in nodes {
                mark_chat_mode_subtree_theme_owned(tree, nid);
            }
        },
        (),
    );
}

/// Resolves the semantic accent color for `mode` from the active [`ThemePalette`].
///
/// # Arguments
///
/// - `&ChatExecutionMode` - Active chat execution mode.
/// - `ThemePalette` - Live theme palette tokens.
///
/// # Returns
///
/// - `Color` - Semantic accent color for the mode badge and banner border tint.
#[must_use]
fn resolve_mode_accent(mode: &ChatExecutionMode, palette: ThemePalette) -> Color {
    match mode {
        ChatExecutionMode::Standard => palette.get_muted_foreground(),
        ChatExecutionMode::Swarm { .. } => palette.get_primary(),
        ChatExecutionMode::Goal { verified, .. } => {
            if *verified {
                palette.get_success()
            } else {
                palette.get_primary()
            }
        }
        ChatExecutionMode::Loop { .. } => palette.get_warning(),
        ChatExecutionMode::Plan { .. } => palette.get_muted_foreground(),
    }
}

/// Resolves the semantic status dot and tint accent color for a [`SwarmWorkerState`].
///
/// # Arguments
///
/// - `SwarmWorkerState` - Current lifecycle state of a Swarm worker.
/// - `ThemePalette` - Live theme palette tokens.
///
/// # Returns
///
/// - `Color` - Semantic state accent color.
#[must_use]
fn resolve_worker_state_color(state: SwarmWorkerState, palette: ThemePalette) -> Color {
    match state {
        SwarmWorkerState::Working => palette.get_primary(),
        SwarmWorkerState::Waiting => palette.get_muted_foreground(),
        SwarmWorkerState::Done => palette.get_success(),
        SwarmWorkerState::Killed => palette.get_destructive(),
    }
}

/// Builds a uniform `28px` pill action button with bit-exact idle/hover radius and border parity.
///
/// # Arguments
///
/// - `&str` - Compact button label text.
/// - `&str` - Screen-reader accessibility label.
/// - `bool` - Whether the button renders in its active toggled tint state.
/// - `Color` - Effective surface background behind the button for WCAG contrast blending.
/// - `ThemePalette` - Live theme palette tokens.
/// - `ThemeGeometry` - Live theme geometry tokens for concentric button radii.
/// - `Rc<dyn Fn()>` - Click handler invoked on activation.
///
/// # Returns
///
/// - `NodeId` - Mounted uniform `28px` action button handle.
#[must_use]
fn build_mode_action_button(
    label: &str,
    a11y: &str,
    highlighted: bool,
    surface_bg: Color,
    palette: ThemePalette,
    geometry: ThemeGeometry,
    handler: Rc<dyn Fn()>,
) -> NodeId {
    let accent: Color = palette.get_primary();
    let idle_bg: Color = if highlighted {
        ThemeTokens::blend_over(accent.with_alpha(CHAT_MODE_BADGE_TINT_ALPHA), surface_bg)
    } else {
        palette.get_card()
    };
    let hover_bg: Color = if highlighted {
        ThemeTokens::blend_over(
            accent.with_alpha(CHAT_MODE_BADGE_TINT_ALPHA.saturating_add(CHAT_MODE_BTN_HOVER_ALPHA)),
            surface_bg,
        )
    } else {
        ThemeTokens::blend_over(
            palette
                .get_foreground()
                .with_alpha(CHAT_MODE_BTN_HOVER_ALPHA),
            idle_bg,
        )
    };
    let border_col: Color = if highlighted {
        accent
    } else {
        palette.get_border()
    };
    let fg_col: Color = if highlighted {
        palette.readable_foreground_with(accent, idle_bg)
    } else {
        palette.readable_foreground_with(palette.get_foreground(), idle_bg)
    };
    let btn_radius: f32 = geometry.get_radius_sm();
    let btn_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(56.0))
        Height::Size(Length::Number(CHAT_MODE_ACTION_BTN_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(0.0, 10.0, 0.0, 10.0))
        Paint::Background(idle_bg)
        Paint::Border(Border::new(1.0, border_col))
        Paint::Radius(Length::Number(btn_radius))
        Layout::Overflow(Overflow::Hidden)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg_col)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let label_str: String = label.to_string();
    let a11y_str: String = a11y.to_string();
    let on_click = move |_: &Event| {
        handler();
    };
    let btn_node: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_str
            on_click: on_click
            text {
                style: lbl_style
                { label_str }
            }
        }
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(1.0, border_col))
        Paint::Radius(Length::Number(btn_radius))
    }
    .get_paint();
    attach_chat_mode_hover_paint(btn_node, hover_paint);
    btn_node
}

/// Builds the collapsible inline Live Swarm Board card showing worker roster badges and `#seq` board messages.
///
/// # Arguments
///
/// - `&SwarmBoardSnapshot` - Live immutable snapshot of the Swarm board.
/// - `AppLocale` - Active UI locale.
/// - `ThemePalette` - Active live theme palette tokens.
/// - `ThemeGeometry` - Active live theme geometry tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted collapsible Swarm Board card handle.
#[must_use]
fn build_inline_swarm_board_card(
    snapshot: &SwarmBoardSnapshot,
    locale: AppLocale,
    palette: ThemePalette,
    geo: ThemeGeometry,
) -> NodeId {
    let card_bg: Color = palette.get_card();
    let title_fg: Color = palette.readable_foreground_with(palette.get_foreground(), card_bg);
    let muted_fg: Color = palette.readable_foreground_with(palette.get_muted_foreground(), card_bg);
    let board_title: String = if snapshot.get_title().trim().is_empty() {
        DEFAULT_SWARM_BOARD_TITLE.to_string()
    } else {
        snapshot.get_title().clone()
    };
    let worker_count: usize = snapshot.get_workers().len();
    let worker_noun: &str = if worker_count == 1 {
        t(locale, I18N_KEY_CHAT_MODES_WORKER_SINGULAR)
    } else {
        t(locale, I18N_KEY_CHAT_MODES_WORKER_PLURAL)
    };
    let meta_caption: String = format!(
        "#{} · {worker_count} {worker_noun}",
        snapshot.get_head_seq()
    );
    let title_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(title_fg)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let meta_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(11.0))
        Text::Color(muted_fg)
        Flex::Shrink(FlexFactor::None)
    };
    let header_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Width::Min(Length::Number(0.0))
    };
    let header_row: NodeId = view! {
        row {
            style: header_row_style
            text {
                style: title_style
                { board_title }
            }
            text {
                style: meta_style
                { meta_caption }
            }
        }
    };
    let mut roster_children: Vec<NodeId> = Vec::new();
    if snapshot.get_workers().is_empty() {
        let empty_workers_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Color(muted_fg)
            Text::Overflow(TextOverflow::Wrap)
        };
        let empty_node: NodeId = view! {
            text {
                style: empty_workers_style
                { t(locale, I18N_KEY_CHAT_MODES_EMPTY_WORKERS) }
            }
        };
        roster_children.push(empty_node);
    } else {
        for worker in snapshot.get_workers() {
            let state_col: Color = resolve_worker_state_color(worker.get_state(), palette);
            let pill_bg: Color =
                ThemeTokens::blend_over(state_col.with_alpha(CHAT_MODE_POST_BG_ALPHA), card_bg);
            let pill_fg: Color =
                palette.readable_foreground_with(palette.get_foreground(), pill_bg);
            let dot_style: Style = style! {
                Width::Size(Length::Number(CHAT_MODE_DOT_PX))
                Height::Size(Length::Number(CHAT_MODE_DOT_PX))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(state_col)
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let pill_txt: String = format!(
                "@{} · {} · {}",
                worker.get_name(),
                worker.get_role(),
                I18nLabels::swarm_worker_state(locale, worker.get_state())
            );
            let txt_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(pill_fg)
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let pill_style: Style = style! {
                Width::Size(Length::FitContent)
                Height::Size(Length::Number(CHAT_MODE_WORKER_PILL_HEIGHT_PX))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(5.0))
                Space::Padding(Edges::new(0.0, 8.0, 0.0, 7.0))
                Paint::Background(pill_bg)
                Paint::Border(Border::new(1.0, state_col.with_alpha(96)))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Flex::Shrink(FlexFactor::None)
            };
            let worker_pill: NodeId = view! {
                row {
                    style: pill_style
                    view {
                        style: dot_style
                    }
                    text {
                        style: txt_style
                        { pill_txt }
                    }
                }
            };
            roster_children.push(worker_pill);
        }
    }
    let roster_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Width::Min(Length::Number(0.0))
    };
    let roster_row: NodeId = view! {
        row {
            style: roster_style
        }
    };
    let mut msg_children: Vec<NodeId> = Vec::new();
    if snapshot.get_messages().is_empty() {
        let empty_msg_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Color(muted_fg)
            Text::Overflow(TextOverflow::Wrap)
        };
        let empty_msg_node: NodeId = view! {
            text {
                style: empty_msg_style
                { t(locale, I18N_KEY_CHAT_MODES_EMPTY_MESSAGES) }
            }
        };
        msg_children.push(empty_msg_node);
    } else {
        let post_bg: Color = ThemeTokens::blend_over(
            palette.get_foreground().with_alpha(CHAT_MODE_POST_BG_ALPHA),
            card_bg,
        );
        let post_fg: Color = palette.readable_foreground_with(palette.get_foreground(), post_bg);
        let post_seq_fg: Color = palette.readable_foreground_with(palette.get_primary(), post_bg);
        let post_ts_fg: Color =
            palette.readable_foreground_with(palette.get_muted_foreground(), post_bg);
        for post in snapshot.get_messages() {
            let seq_text: String = format!("#{}", post.get_seq());
            let sender_text: String = format!("@{}", post.get_sender());
            let ts_text: String = post.get_timestamp().clone();
            let body_text: String = post.get_text().clone();
            let seq_style: Style = style! {
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(post_seq_fg)
                Flex::Shrink(FlexFactor::None)
            };
            let sender_style: Style = style! {
                Text::Size(Length::Number(11.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(post_fg)
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let ts_style: Style = style! {
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(10.5))
                Text::Color(post_ts_fg)
                Flex::Shrink(FlexFactor::None)
            };
            let meta_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(6.0))
                Width::Min(Length::Number(0.0))
            };
            let body_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Color(post_fg)
                Text::Overflow(TextOverflow::Wrap)
            };
            let post_card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(2.0))
                Space::Padding(Edges::new(6.0, 8.0, 6.0, 8.0))
                Paint::Background(post_bg)
                Paint::Radius(Length::Number(geo.get_radius_sm()))
                Flex::Shrink(FlexFactor::None)
                Width::Min(Length::Number(0.0))
            };
            let post_node: NodeId = view! {
                column {
                    style: post_card_style
                    row {
                        style: meta_row_style
                        text {
                            style: seq_style
                            { seq_text }
                        }
                        text {
                            style: sender_style
                            { sender_text }
                        }
                        text {
                            style: ts_style
                            { ts_text }
                        }
                    }
                    text {
                        style: body_style
                        { body_text }
                    }
                }
            };
            msg_children.push(post_node);
        }
    }
    let log_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Max(Length::Number(CHAT_MODE_BOARD_MAX_HEIGHT_PX))
        Layout::Overflow(Overflow::Scroll)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(0.0, DESKTOP_SCROLLBAR_GUTTER_PX, 0.0, 0.0))
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
    };
    let log_col: NodeId = view! {
        column {
            style: log_style
        }
    };
    let board_card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(10.0, 10.0, 10.0, 10.0))
        Paint::Background(card_bg)
        Paint::Border(Border::new(1.0, palette.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
    };
    let board_a11y: String = t(locale, I18N_KEY_CHAT_MODES_A11Y_BOARD).to_string();
    let board_card: NodeId = view! {
        column {
            style: board_card_style
            role: A11yRole::Group
            a11y_label: board_a11y
            { header_row }
            { roster_row }
            { log_col }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for child in roster_children {
                tree.append_child(roster_row, child);
            }
            for child in msg_children {
                tree.append_child(log_col, child);
            }
        },
        (),
    );
    board_card
}

/// Mounts the compact, minimalist inline Chat Mode Banner (hidden via `Display::None` in `Standard` mode) with a toggleable Live Swarm Board card.
///
/// # Arguments
///
/// - `Signal<ChatExecutionMode>` - Reactive active chat mode signal (`Standard`, `Swarm`, `Goal`, `Loop`, or `Plan`).
/// - `Signal<SwarmBoardSnapshot>` - Reactive live Swarm Board snapshot signal rendered when Swarm Board is open.
/// - `ThemeTokens` - Active design tokens supporting live Dark/Light switching.
/// - `FToggle` - Callback invoked when the user clicks the Swarm `Board` toggle pill.
/// - `FStop` - Callback invoked when the user clicks `Stop` on active Swarm, Goal, or Loop mode.
/// - `FExit` - Callback invoked when the user clicks `Exit Plan` on active Plan mode.
///
/// # Returns
///
/// - `NodeId` - Mounted root container handle ready to embed inside the Chat column.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_active_chat_mode_banner<FToggle, FStop, FExit>(
    mode_sig: Signal<ChatExecutionMode>,
    board_sig: Signal<SwarmBoardSnapshot>,
    tokens: ThemeTokens,
    on_toggle_board: FToggle,
    on_stop_mode: FStop,
    on_exit_plan: FExit,
) -> NodeId
where
    FToggle: Fn() + 'static,
    FStop: Fn() + 'static,
    FExit: Fn() + 'static,
{
    view! {
        ActiveChatModeBanner {
            mode_sig: mode_sig
            board_sig: board_sig
            tokens: tokens
            on_toggle_board: on_toggle_board
            on_stop_mode: on_stop_mode
            on_exit_plan: on_exit_plan
        }
    }
}

/// Renders the active chat execution mode banner backing [`ActiveChatModeBanner`].
///
/// # Arguments
///
/// - `Signal<ChatExecutionMode>` - Reactive mode signal.
/// - `Signal<SwarmBoardSnapshot>` - Reactive Swarm board snapshot signal.
/// - `ThemeTokens` - Active design tokens.
/// - `ChatModeActionHandler` - Callback invoked when toggling the Swarm board.
/// - `ChatModeActionHandler` - Callback invoked when stopping the active mode.
/// - `ChatModeActionHandler` - Callback invoked when exiting Plan mode.
///
/// # Returns
///
/// - `NodeId` - Mounted root container handle ready to embed inside the Chat column.
#[must_use]
pub(crate) fn render_active_chat_mode_banner(
    mode_sig: Signal<ChatExecutionMode>,
    board_sig: Signal<SwarmBoardSnapshot>,
    tokens: ThemeTokens,
    toggle_cb: ChatModeActionHandler,
    stop_cb: ChatModeActionHandler,
    exit_cb: ChatModeActionHandler,
) -> NodeId {
    let initially_active: bool = mode_sig.get_untracked().is_active();
    let mut root_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(6.0))
        Flex::Shrink(FlexFactor::None)
        Width::Min(Length::Number(0.0))
    };
    if !initially_active {
        let _: &mut LayoutStyle = root_style.get_mut_layout().set_display(Display::None);
    }
    let build_children = move || -> Vec<NodeId> {
        let mode: ChatExecutionMode = mode_sig.get();
        if !mode.is_active() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let accent: Color = resolve_mode_accent(&mode, lp);
        let strip_bg: Color =
            ThemeTokens::blend_over(accent.with_alpha(CHAT_MODE_STRIP_TINT_ALPHA), lp.get_card());
        let badge_bg: Color =
            ThemeTokens::blend_over(accent.with_alpha(CHAT_MODE_BADGE_TINT_ALPHA), strip_bg);
        let badge_fg: Color = lp.readable_foreground_with(accent, badge_bg);
        let summary_fg: Color = lp.readable_foreground_with(lp.get_foreground(), strip_bg);
        let mode_loc: AppLocale = current_ui_locale();
        let badge_text: String = match &mode {
            ChatExecutionMode::Plan { .. } => {
                t(mode_loc, I18N_KEY_CHAT_MODE_PLAN_READONLY).to_string()
            }
            _ => mode.badge_label(),
        };
        let summary_text: String = mode.summary_text();
        let badge_txt_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(badge_fg)
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let badge_pill_style: Style = style! {
            Width::Size(Length::FitContent)
            Height::Size(Length::Number(CHAT_MODE_BADGE_HEIGHT_PX))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Padding(Edges::new(0.0, 8.0, 0.0, 8.0))
            Paint::Background(badge_bg)
            Paint::Radius(Length::Number(RADIUS_PILL))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let summary_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(summary_fg)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Interact::PointerEvents(PointerEvents::None)
        };
        let left_group_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
        };
        let actions_row_style: Style = style! {
            Width::Max(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(6.0))
            Flex::Shrink(FlexFactor::One)
        };
        let strip_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::new(6.0, 10.0, 6.0, 10.0))
            Paint::Background(strip_bg)
            Paint::Border(Border::new(1.0, accent.with_alpha(90)))
            Paint::Radius(Length::Number(lg.get_radius_md()))
            Flex::Shrink(FlexFactor::None)
            Width::Min(Length::Number(0.0))
        };
        let mut action_buttons: Vec<NodeId> = Vec::new();
        match &mode {
            ChatExecutionMode::Swarm { board_open, .. } => {
                action_buttons.push(build_mode_action_button(
                    t(mode_loc, I18N_KEY_CHAT_MODE_BOARD),
                    t(mode_loc, I18N_KEY_CHAT_MODES_A11Y_TOGGLE_BOARD),
                    *board_open,
                    strip_bg,
                    lp,
                    lg,
                    Rc::clone(&toggle_cb),
                ));
                action_buttons.push(build_mode_action_button(
                    t(mode_loc, I18N_KEY_CHAT_MODE_STOP),
                    t(mode_loc, I18N_KEY_CHAT_MODES_A11Y_STOP),
                    false,
                    strip_bg,
                    lp,
                    lg,
                    Rc::clone(&stop_cb),
                ));
            }
            ChatExecutionMode::Goal { .. } | ChatExecutionMode::Loop { .. } => {
                action_buttons.push(build_mode_action_button(
                    t(mode_loc, I18N_KEY_CHAT_MODE_STOP),
                    t(mode_loc, I18N_KEY_CHAT_MODES_A11Y_STOP),
                    false,
                    strip_bg,
                    lp,
                    lg,
                    Rc::clone(&stop_cb),
                ));
            }
            ChatExecutionMode::Plan { .. } => {
                action_buttons.push(build_mode_action_button(
                    t(mode_loc, I18N_KEY_CHAT_MODE_EXIT_PLAN),
                    t(mode_loc, I18N_KEY_CHAT_MODES_A11Y_EXIT_PLAN),
                    false,
                    strip_bg,
                    lp,
                    lg,
                    Rc::clone(&exit_cb),
                ));
            }
            ChatExecutionMode::Standard => {}
        }
        let mut actions_row_node: NodeId = NodeId::default();
        let banner_a11y: String = t(mode_loc, I18N_KEY_CHAT_MODES_A11Y_BANNER).to_string();
        let strip_node: NodeId = view! {
            row {
                style: strip_style
                role: A11yRole::Group
                a11y_label: banner_a11y
                row {
                    style: left_group_style
                    row {
                        style: badge_pill_style
                        text {
                            style: badge_txt_style
                            { badge_text }
                        }
                    }
                    text {
                        style: summary_style
                        { summary_text }
                    }
                }
                row {
                    node_ref: actions_row_node
                    style: actions_row_style
                }
            }
        };
        let ctx_a: Context = Context::current();
        ctx_a.get_scene().with_write(
            |tree: &mut SceneTree| {
                for btn in action_buttons {
                    tree.append_child(actions_row_node, btn);
                }
            },
            (),
        );
        let mut out: Vec<NodeId> = vec![strip_node];
        if mode.is_swarm_board_open() {
            let snap: SwarmBoardSnapshot = board_sig.get();
            out.push(build_inline_swarm_board_card(&snap, mode_loc, lp, lg));
        }
        mark_chat_mode_nodes_theme_owned(&out);
        out
    };
    let root: NodeId = view! {
        column {
            style: root_style
            bind_children: build_children
        }
    };
    let ctx: Context = Context::current();
    let scene_for_vis: SceneHandle = ctx.get_scene().clone();
    let prev_active: Cell<bool> = Cell::new(mode_sig.get_untracked().is_active());
    let (banner_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let is_active: bool = mode_sig.get().is_active();
            let _: bool = prev_active.replace(is_active);
            scene_for_vis.with_write(
                |tree: &mut SceneTree| {
                    let next_display: Display = if is_active {
                        Display::Flex
                    } else {
                        Display::None
                    };
                    tree.clear_subtree_hover(root);
                    tree.cancel_node_transitions(root);
                    if let Some(node) = tree.get_node_mut(root) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(next_display);
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_opacity(1.0)
                            .set_pointer_events(if is_active {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            })
                            .set_transform(Transform2D::default());
                        let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(root, dirty_layout | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, banner_scope);
        },
        (),
    );
    root
}
