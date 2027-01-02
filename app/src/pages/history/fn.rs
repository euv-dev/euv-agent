use super::*;

/// Mounts a single interactive action row inside the floating sidebar thread context menu.
///
/// # Arguments
///
/// - `&'static str` - Vector icon key rendered at the leading edge of the row.
/// - `String` - Localized action label text and accessible button label.
/// - `bool` - Whether the action uses destructive accent styling.
/// - `ThemePalette` - Active live theme palette.
/// - `ThemeGeometry` - Active live theme geometry.
/// - `F` - Click callback invoked when the row is activated.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive context menu action row handle.
#[must_use]
fn mount_history_context_menu_row<F>(
    icon_key: &'static str,
    label_str: String,
    is_destructive: bool,
    lp: ThemePalette,
    lg: ThemeGeometry,
    on_act: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let fg_col: Color = if is_destructive {
        lp.get_destructive()
    } else {
        lp.get_foreground()
    };
    let hover_bg: Color = if is_destructive {
        ThemeTokens::blend_over(lp.get_destructive().with_alpha(28), lp.get_card())
    } else {
        lp.get_accent()
    };
    let press_bg: Color = if is_destructive {
        ThemeTokens::blend_over(lp.get_destructive().with_alpha(48), lp.get_card())
    } else {
        lp.get_muted()
    };
    let icon_style: Style = style! {
        Width::Size(Length::Number(HIST_CONTEXT_MENU_ICON_PX))
        Height::Size(Length::Number(HIST_CONTEXT_MENU_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        draw_exquisite_icon_by_key(icon_key, bounds, dl, fg_col);
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg_col)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let row_r: f32 = lg.get_radius_sm();
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(32.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
        Paint::Radius(Length::Number(row_r))
        Paint::Background(COLOR_TRANSPARENT)
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let a11y_lbl: String = label_str.clone();
    let row_node: NodeId = view! {
        row {
            style: row_style
            role: A11yRole::Button
            a11y_label: a11y_lbl
            on_click: move |ev: &Event| {
                on_act(ev);
            }
            canvas {
                style: icon_style
                painter: paint_icon
            }
            text {
                style: lbl_style
                { label_str }
            }
        }
    };
    attach_history_interactive_paint(
        row_node,
        COLOR_TRANSPARENT,
        hover_bg,
        press_bg,
        Border::new(0.0, COLOR_TRANSPARENT),
        row_r,
    );
    row_node
}

/// Formats a localized history multi-select template string by replacing `{count}` with `count`.
///
/// # Arguments
///
/// - `&str` - Localized template string optionally containing `{count}`.
/// - `usize` - Number of currently selected conversation threads.
///
/// # Returns
///
/// - `String` - Formatted user-facing count label.
#[must_use]
pub(crate) fn format_history_count_label(template: &str, count: usize) -> String {
    let count_str: String = count.to_string();
    if template.contains(HIST_COUNT_PLACEHOLDER) {
        template.replace(HIST_COUNT_PLACEHOLDER, &count_str)
    } else {
        format!("{template} ({count_str})")
    }
}

/// Builds the leading 16x16 rounded multi-select checkbox node for a conversation thread row.
///
/// # Arguments
///
/// - `bool` - Whether the conversation thread is currently selected.
/// - `ThemePalette` - Active live theme palette.
/// - `ThemeGeometry` - Active live theme geometry.
///
/// # Returns
///
/// - `NodeId` - Mounted non-interactive checkbox visual node handle.
#[must_use]
fn build_history_checkbox(checked: bool, lp: ThemePalette, lg: ThemeGeometry) -> NodeId {
    let border_w: f32 = lg.get_border_width().max(1.0);
    if checked {
        let pri: Color = lp.get_primary();
        let pri_fg: Color = lp.readable_foreground_with(lp.get_primary_foreground(), pri);
        let box_style: Style = style! {
            Width::Size(Length::Number(HIST_CHECKBOX_SIZE_PX))
            Height::Size(Length::Number(HIST_CHECKBOX_SIZE_PX))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Paint::Background(pri)
            Paint::Border(Border::new(border_w, pri))
            Paint::Radius(Length::Number(HIST_CHECKBOX_RADIUS_PX))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let icon_style: Style = style! {
            Width::Size(Length::Number(HIST_CHECKBOX_ICON_PX))
            Height::Size(Length::Number(HIST_CHECKBOX_ICON_PX))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let paint_check = move |bounds: Rect, dl: &mut DisplayList| {
            draw_exquisite_icon_by_key(ICON_KEY_CHECK, bounds, dl, pri_fg);
        };
        view! {
            row {
                style: box_style
                canvas {
                    style: icon_style
                    painter: paint_check
                }
            }
        }
    } else {
        let box_style: Style = style! {
            Width::Size(Length::Number(HIST_CHECKBOX_SIZE_PX))
            Height::Size(Length::Number(HIST_CHECKBOX_SIZE_PX))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Paint::Background(COLOR_TRANSPARENT)
            Paint::Border(Border::new(border_w, lp.get_border()))
            Paint::Radius(Length::Number(HIST_CHECKBOX_RADIUS_PX))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        view! {
            row {
                style: box_style
            }
        }
    }
}

/// Attaches reactive hover/press surface feedback and 320ms long-press multi-select detection onto a conversation thread row node.
///
/// # Arguments
///
/// - `NodeId` - Target mounted conversation thread row node handle.
/// - `&AgentClientState` - Shared reactive client state.
/// - `String` - Conversation thread identifier represented by this row.
/// - `HistoryRowPaintConfig` - Resting, hover, and pressed backgrounds, invariant border, and corner radius.
/// - `HistoryHoldControl` - Shared pane-level long-press suppression flag, active timer ID, generation counter, and active held thread slot.
fn attach_history_thread_row_interaction(
    node_id: NodeId,
    state: &AgentClientState,
    thread_id: String,
    paint_cfg: HistoryRowPaintConfig,
    hold_ctrl: HistoryHoldControl,
) {
    let (idle_bg_cell, hover_bg, press_bg_cell, border, radius): HistoryRowPaintConfig = paint_cfg;
    let (long_press_consumed, hold_timer_id, hold_gen, hold_thread): HistoryHoldControl = hold_ctrl;
    let mut ctx: Context = Context::current();
    let hov_sig: Signal<bool> = Signal::new(false);
    let press_sig: Signal<bool> = Signal::new(false);
    let down_origin: Rc<Cell<Option<Point>>> = Rc::new(Cell::new(None));
    let h_scene: SceneHandle = ctx.get_scene().clone();
    ctx.on_pointer_enter(node_id, move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(true);
    });
    let ctx_leave: Context = ctx.clone();
    let timer_leave: Rc<Cell<u64>> = Rc::clone(&hold_timer_id);
    let gen_leave: Rc<Cell<u64>> = Rc::clone(&hold_gen);
    let thread_leave: Rc<RefCell<Option<String>>> = Rc::clone(&hold_thread);
    let origin_leave: Rc<Cell<Option<Point>>> = Rc::clone(&down_origin);
    ctx.on_pointer_leave(node_id, move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(false);
        let _: bool = press_sig.set_if_changed(false);
        origin_leave.set(None);
        let prev_tid: u64 = timer_leave.replace(0);
        ctx_leave.cancel_timeout(prev_tid);
        gen_leave.set(gen_leave.get().wrapping_add(1));
        if let Ok(mut slot) = thread_leave.try_borrow_mut() {
            *slot = None;
        }
    });
    let st_down: AgentClientState = state.clone();
    let ctx_down: Context = ctx.clone();
    let consumed_down: Rc<Cell<bool>> = Rc::clone(&long_press_consumed);
    let timer_down: Rc<Cell<u64>> = Rc::clone(&hold_timer_id);
    let gen_down: Rc<Cell<u64>> = Rc::clone(&hold_gen);
    let thread_down: Rc<RefCell<Option<String>>> = Rc::clone(&hold_thread);
    let origin_down: Rc<Cell<Option<Point>>> = Rc::clone(&down_origin);
    let tid_down: String = thread_id;
    ctx.on_pointer_down(node_id, move |ev: &Event| {
        consumed_down.set(false);
        let prev_tid: u64 = timer_down.replace(0);
        ctx_down.cancel_timeout(prev_tid);
        let next_gen: u64 = gen_down.get().wrapping_add(1);
        gen_down.set(next_gen);
        let _: bool = press_sig.set_if_changed(true);
        if let EventKind::PointerDown(pt) = ev.get_kind() {
            origin_down.set(Some(*pt));
        } else {
            origin_down.set(None);
        }
        if let Ok(mut slot) = thread_down.try_borrow_mut() {
            *slot = Some(tid_down.clone());
        }
        if !st_down.get_history_multi_select().get_untracked() {
            let st_arm: AgentClientState = st_down.clone();
            let consumed_arm: Rc<Cell<bool>> = Rc::clone(&consumed_down);
            let timer_arm: Rc<Cell<u64>> = Rc::clone(&timer_down);
            let gen_arm: Rc<Cell<u64>> = Rc::clone(&gen_down);
            let thread_arm: Rc<RefCell<Option<String>>> = Rc::clone(&thread_down);
            let tid_arm: String = tid_down.clone();
            let tid: u64 = ctx_down.schedule_timeout(HIST_LONG_PRESS_HOLD_MS, move || {
                if gen_arm.get() == next_gen
                    && press_sig.get_untracked()
                    && !st_arm.get_history_multi_select().get_untracked()
                {
                    consumed_arm.set(true);
                    let _: u64 = timer_arm.replace(0);
                    if let Ok(mut slot) = thread_arm.try_borrow_mut() {
                        *slot = None;
                    }
                    st_arm.enter_history_multi_select(&tid_arm);
                }
            });
            timer_down.set(tid);
        }
    });
    let st_move: AgentClientState = state.clone();
    let ctx_move: Context = ctx.clone();
    let consumed_move: Rc<Cell<bool>> = Rc::clone(&long_press_consumed);
    let timer_move: Rc<Cell<u64>> = Rc::clone(&hold_timer_id);
    let gen_move: Rc<Cell<u64>> = Rc::clone(&hold_gen);
    let thread_move: Rc<RefCell<Option<String>>> = Rc::clone(&hold_thread);
    let origin_move: Rc<Cell<Option<Point>>> = Rc::clone(&down_origin);
    ctx.on_pointer_move(node_id, move |ev: &Event| {
        if let EventKind::PointerMove(pt) = ev.get_kind()
            && let Some(origin) = origin_move.get()
        {
            let dx: f32 = pt.get_x() - origin.get_x();
            let dy: f32 = pt.get_y() - origin.get_y();
            if dx.hypot(dy) > HIST_LONG_PRESS_DRAG_CANCEL_PX {
                let _: bool = press_sig.set_if_changed(false);
                consumed_move.set(true);
                let prev_tid: u64 = timer_move.replace(0);
                ctx_move.cancel_timeout(prev_tid);
                gen_move.set(gen_move.get().wrapping_add(1));
                if let Ok(mut slot) = thread_move.try_borrow_mut() {
                    *slot = None;
                }
                if dx <= -SHELL_DRAWER_COLLAPSE_THRESHOLD_PX
                    && dx.abs() > dy.abs() * SHELL_SWIPE_DIR_RATIO
                    && st_move.get_tablet_history_drawer_open().get_untracked()
                {
                    origin_move.set(None);
                    st_move.close_overlay(OverlayLayer::TabletHistoryDrawer);
                }
            }
        }
    });
    let ctx_up: Context = ctx.clone();
    let timer_up: Rc<Cell<u64>> = Rc::clone(&hold_timer_id);
    let gen_up: Rc<Cell<u64>> = Rc::clone(&hold_gen);
    let thread_up: Rc<RefCell<Option<String>>> = Rc::clone(&hold_thread);
    let origin_up: Rc<Cell<Option<Point>>> = Rc::clone(&down_origin);
    ctx.on_pointer_up(node_id, move |_: &Event| {
        let _: bool = press_sig.set_if_changed(false);
        origin_up.set(None);
        let prev_tid: u64 = timer_up.replace(0);
        ctx_up.cancel_timeout(prev_tid);
        gen_up.set(gen_up.get().wrapping_add(1));
        if let Ok(mut slot) = thread_up.try_borrow_mut() {
            *slot = None;
        }
    });
    let ctx_cancel: Context = ctx.clone();
    let timer_cancel: Rc<Cell<u64>> = Rc::clone(&hold_timer_id);
    let gen_cancel: Rc<Cell<u64>> = Rc::clone(&hold_gen);
    let thread_cancel: Rc<RefCell<Option<String>>> = Rc::clone(&hold_thread);
    let origin_cancel: Rc<Cell<Option<Point>>> = Rc::clone(&down_origin);
    ctx.on_pointer_cancel(node_id, move |_: &Event| {
        let _: bool = press_sig.set_if_changed(false);
        origin_cancel.set(None);
        let prev_tid: u64 = timer_cancel.replace(0);
        ctx_cancel.cancel_timeout(prev_tid);
        gen_cancel.set(gen_cancel.get().wrapping_add(1));
        if let Ok(mut slot) = thread_cancel.try_borrow_mut() {
            *slot = None;
        }
    });
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let is_hov: bool = hov_sig.get();
            let is_press: bool = press_sig.get();
            let next_bg: Color = if is_press {
                press_bg_cell.get()
            } else if is_hov {
                hover_bg
            } else {
                idle_bg_cell.get()
            };
            h_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(node_id) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_bg))
                            .set_border(border);
                        tree.mark_dirty(node_id, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(border.get_width(), border.get_color()))
        Paint::Radius(Length::Number(radius))
    }
    .get_paint();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(node_id) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            tree.attach_scope(node_id, scope);
        },
        (),
    );
}

/// Attaches reactive hover + pressed surface feedback and keyboard focusability onto a sidebar row node.
///
/// # Arguments
///
/// - `NodeId` - Target mounted scene node handle.
/// - `Color` - Resting background color.
/// - `Color` - Hover background color.
/// - `Color` - Pressed background color.
/// - `Border` - Hover-invariant border preserved across all interaction states.
/// - `f32` - Corner radius in logical pixels.
fn attach_history_interactive_paint(
    node_id: NodeId,
    _idle_bg: Color,
    hover_bg: Color,
    _press_bg: Color,
    border: Border,
    radius: f32,
) {
    let ctx: Context = Context::current();
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(border.get_width(), border.get_color()))
        Paint::Radius(Length::Number(radius))
    }
    .get_paint();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(node_id) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
        },
        (),
    );
}

/// Marks `root` and every descendant node inside `tree` as reactively theme-owned so root-level in-place remapping never overwrites freshly themed children.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active retained scene tree.
/// - `NodeId` - Subtree root node handle.
fn mark_history_subtree_theme_owned(tree: &mut SceneTree, root: NodeId) {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        tree.set_theme_owned(nid, true);
        for child in tree.children_iter(nid) {
            stack.push(child);
        }
    }
}

/// Marks every node subtree in `nodes` as reactively theme-owned inside the current scene tree.
///
/// # Arguments
///
/// - `&[NodeId]` - Mounted subtree root node handles.
fn mark_history_nodes_theme_owned(nodes: &[NodeId]) {
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for &nid in nodes.iter() {
                mark_history_subtree_theme_owned(tree, nid);
            }
        },
        (),
    );
}

/// Formats a sidebar thread title, stripping legacy `↳` prefixes and deduplicating `@agent` when already prefixed on sub-session rows.
///
/// # Arguments
///
/// - `usize` - Tree nesting depth (`0` for root threads).
/// - `&str` - Localized base thread title.
/// - `Option<&str>` - Optional sub-agent roster name associated with this thread.
///
/// # Returns
///
/// - `String` - Clean single-line display title without duplicate `@agent` prefixes.
#[must_use]
pub(crate) fn format_sidebar_thread_title(
    depth: usize,
    base_title: &str,
    subagent_name: Option<&str>,
) -> String {
    let clean_base: &str = base_title
        .trim()
        .trim_start_matches(HIST_LEGACY_CHILD_ARROW_PREFIX)
        .trim();
    if depth == 0 {
        return clean_base.to_string();
    }
    let Some(raw_agent) = subagent_name else {
        return clean_base.to_string();
    };
    let clean_agent: &str = raw_agent.trim().trim_start_matches('@');
    if clean_agent.is_empty() {
        return clean_base.to_string();
    }
    if clean_base.is_empty() {
        return format!("@{clean_agent}");
    }
    let expected_prefix: String = format!("@{clean_agent}");
    let base_lower: String = clean_base.to_ascii_lowercase();
    let prefix_lower: String = expected_prefix.to_ascii_lowercase();
    if let Some(rest) = base_lower.strip_prefix(prefix_lower.as_str()) {
        let has_sep: bool = rest
            .chars()
            .next()
            .is_some_and(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_' && ch != '-');
        let boundary_ok: bool = rest.is_empty() || has_sep;
        if boundary_ok {
            return clean_base.to_string();
        }
    }
    format!("@{clean_agent} · {clean_base}")
}

/// Formats the pure text metadata line and accessibility suffix for a sidebar thread row without allocating any [`SceneNode`]s.
///
/// # Arguments
///
/// - `usize` - Total message count in the thread.
/// - `&str` - Formatted updated-at timestamp label.
/// - `ThreadRunStatus` - Current thread run status.
/// - `u64` - Elapsed execution duration in seconds.
/// - `&str` - Active tool status hint.
/// - `AppLocale` - Active UI locale.
///
/// # Returns
///
/// - `(String, String)` - Formatted metadata line and accessibility status suffix.
#[must_use]
fn format_thread_status_text(
    msg_count: usize,
    updated_at: &str,
    status: ThreadRunStatus,
    elapsed_secs: u64,
    active_hint: &str,
    locale: AppLocale,
) -> (String, String) {
    let elapsed_text: String = format_elapsed_compact(elapsed_secs);
    let msgs_lbl: &str = t(locale, I18N_KEY_SIDEBAR_MSGS_SUFFIX);
    let approval_lbl: &str =
        I18nLabels::thread_run_status(locale, ThreadRunStatus::AwaitingApproval);
    let running_lbl: &str = I18nLabels::thread_run_status(locale, ThreadRunStatus::Running);
    let done_lbl: &str = I18nLabels::thread_run_status(locale, ThreadRunStatus::Completed);
    let failed_lbl: &str = I18nLabels::thread_run_status(locale, ThreadRunStatus::Failed);
    match status {
        ThreadRunStatus::AwaitingApproval => {
            let meta_line: String = if elapsed_secs > 0 {
                format!("{msg_count} {msgs_lbl} · {elapsed_text} · {approval_lbl}")
            } else {
                format!("{msg_count} {msgs_lbl} · {approval_lbl} · {updated_at}")
            };
            let a11y_suffix: String = format!(" · {approval_lbl}");
            (meta_line, a11y_suffix)
        }
        ThreadRunStatus::Running => {
            let trimmed_hint: &str = active_hint.trim();
            let meta_line: String = if !trimmed_hint.is_empty() {
                format!("{running_lbl} · {elapsed_text} · {trimmed_hint}")
            } else {
                format!("{running_lbl} · {elapsed_text} · {msg_count} {msgs_lbl}")
            };
            let a11y_suffix: String = format!(" · {running_lbl} {elapsed_text}");
            (meta_line, a11y_suffix)
        }
        ThreadRunStatus::Completed => {
            let meta_line: String = if elapsed_secs > 0 {
                format!("{msg_count} {msgs_lbl} · {elapsed_text} · {updated_at}")
            } else {
                format!("{msg_count} {msgs_lbl} · {updated_at}")
            };
            let a11y_suffix: String = if elapsed_secs > 0 {
                format!(" · {done_lbl} {elapsed_text}")
            } else {
                format!(" · {done_lbl}")
            };
            (meta_line, a11y_suffix)
        }
        ThreadRunStatus::Failed => {
            let meta_line: String = format!("{msg_count} {msgs_lbl} · {failed_lbl} · {updated_at}");
            let a11y_suffix: String = format!(" · {failed_lbl}");
            (meta_line, a11y_suffix)
        }
        ThreadRunStatus::Idle => {
            let meta_line: String = format!("{msg_count} {msgs_lbl} · {updated_at}");
            (meta_line, String::new())
        }
    }
}

/// Builds the status badge pill, optional live running timer text handle, metadata line, and accessibility status suffix for a single conversation thread row.
///
/// # Arguments
///
/// - `usize` - Number of messages in the conversation thread.
/// - `&str` - Last-updated timestamp display label.
/// - `ThreadRunStatus` - Effective live or persisted thread run status.
/// - `u64` - Active or last run elapsed duration in seconds.
/// - `usize` - Number of pending approval gates on this thread.
/// - `&str` - Active tool or runtime status hint text.
/// - `(AppLocale, Color, ThemePalette, bool)` - Active UI locale, effective row background color, live theme palette tokens, and whether this is a nested child row.
///
/// # Returns
///
/// - `(Option<NodeId>, Option<NodeId>, String, String)` - Optional status badge node, optional live running timer text node, formatted metadata line, and a11y label suffix.
#[must_use]
fn build_thread_status_decoration(
    msg_count: usize,
    updated_at: &str,
    status: ThreadRunStatus,
    elapsed_secs: u64,
    pending_approvals: usize,
    active_hint: &str,
    row_theme: (AppLocale, Color, ThemePalette, bool),
) -> (Option<NodeId>, Option<NodeId>, String, String) {
    let (locale, row_eff_bg, lp, is_child_row): (AppLocale, Color, ThemePalette, bool) = row_theme;
    let elapsed_text: String = format_elapsed_compact(elapsed_secs);
    let approval_lbl: &str =
        I18nLabels::thread_run_status(locale, ThreadRunStatus::AwaitingApproval);
    let (meta_line, a11y_suffix): (String, String) = format_thread_status_text(
        msg_count,
        updated_at,
        status,
        elapsed_secs,
        active_hint,
        locale,
    );
    match status {
        ThreadRunStatus::AwaitingApproval => {
            let warn_col: Color = lp.get_warning();
            let badge_bg: Color =
                ThemeTokens::blend_over(warn_col.with_alpha(HIST_APPROVAL_BADGE_ALPHA), row_eff_bg);
            let badge_fg: Color = lp.readable_foreground_with(lp.get_foreground(), badge_bg);
            let badge_text: String = if pending_approvals > 1 {
                format!("{approval_lbl} ({pending_approvals})")
            } else {
                approval_lbl.to_string()
            };
            let icon_style: Style = style! {
                Width::Size(Length::Number(HIST_STATUS_ICON_PX))
                Height::Size(Length::Number(HIST_STATUS_ICON_PX))
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let paint_warn = move |bounds: Rect, dl: &mut DisplayList| {
                draw_exquisite_icon_by_key(ICON_KEY_WARNING, bounds, dl, badge_fg);
            };
            let txt_style: Style = style! {
                Text::Size(Length::Number(10.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(badge_fg)
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let pill_style: Style = style! {
                Width::Size(Length::FitContent)
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(3.0))
                Paint::Background(badge_bg)
                Paint::Border(Border::new(1.0, warn_col))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Space::Padding(Edges::new(1.5, 6.0, 1.5, 5.0))
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let badge_node: NodeId = view! {
                row {
                    style: pill_style
                    canvas {
                        style: icon_style
                        painter: paint_warn
                    }
                    text {
                        style: txt_style
                        { badge_text }
                    }
                }
            };
            (Some(badge_node), None, meta_line, a11y_suffix)
        }
        ThreadRunStatus::Running => {
            let pri_col: Color = lp.get_primary();
            let badge_bg: Color =
                ThemeTokens::blend_over(pri_col.with_alpha(HIST_BADGE_TINT_ALPHA), row_eff_bg);
            let badge_fg: Color = lp.readable_foreground_with(pri_col, badge_bg);
            let dot_style: Style = style! {
                Width::Size(Length::Number(HIST_SUBTREE_DOT_SIZE_PX))
                Height::Size(Length::Number(HIST_SUBTREE_DOT_SIZE_PX))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(pri_col)
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let timer_style: Style = style! {
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(10.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(badge_fg)
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let pill_style: Style = style! {
                Width::Size(Length::FitContent)
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(4.0))
                Paint::Background(badge_bg)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Space::Padding(Edges::new(1.5, 6.0, 1.5, 6.0))
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let mut timer_text_node: NodeId = NodeId::default();
            let timer_display: String = elapsed_text;
            let badge_node: NodeId = view! {
                row {
                    style: pill_style
                    view {
                        style: dot_style
                    }
                    text {
                        node_ref: timer_text_node
                        style: timer_style
                        { timer_display }
                    }
                }
            };
            (
                Some(badge_node),
                Some(timer_text_node),
                meta_line,
                a11y_suffix,
            )
        }
        ThreadRunStatus::Completed => {
            let badge_opt: Option<NodeId> = if is_child_row {
                if elapsed_secs > 0 {
                    let muted_dur_style: Style = style! {
                        Text::Family(FontFamily::Monospace)
                        Text::Size(Length::Number(10.0))
                        Text::Color(lp.get_muted_foreground())
                        Flex::Shrink(FlexFactor::None)
                        Interact::PointerEvents(PointerEvents::None)
                    };
                    let dur_lbl: String = elapsed_text.clone();
                    Some(view! {
                        text {
                            style: muted_dur_style
                            { dur_lbl }
                        }
                    })
                } else {
                    None
                }
            } else {
                let ok_col: Color = lp.get_success();
                let badge_bg: Color =
                    ThemeTokens::blend_over(ok_col.with_alpha(HIST_BADGE_TINT_ALPHA), row_eff_bg);
                let badge_fg: Color = lp.readable_foreground_with(ok_col, badge_bg);
                let icon_style: Style = style! {
                    Width::Size(Length::Number(HIST_STATUS_ICON_PX))
                    Height::Size(Length::Number(HIST_STATUS_ICON_PX))
                    Flex::Shrink(FlexFactor::None)
                    Interact::PointerEvents(PointerEvents::None)
                };
                let paint_check = move |bounds: Rect, dl: &mut DisplayList| {
                    draw_exquisite_icon_by_key(ICON_KEY_CHECK, bounds, dl, badge_fg);
                };
                let pill_style: Style = style! {
                    Width::Size(Length::FitContent)
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(3.0))
                    Paint::Background(badge_bg)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Space::Padding(Edges::new(2.0, 6.0, 2.0, 6.0))
                    Flex::Shrink(FlexFactor::None)
                    Interact::PointerEvents(PointerEvents::None)
                };
                let node: NodeId = if elapsed_secs > 0 {
                    let timer_style: Style = style! {
                        Text::Family(FontFamily::Monospace)
                        Text::Size(Length::Number(10.0))
                        Text::Weight(FontWeight::SemiBold)
                        Text::Color(badge_fg)
                        Flex::Shrink(FlexFactor::None)
                        Interact::PointerEvents(PointerEvents::None)
                    };
                    let timer_lbl: String = elapsed_text;
                    view! {
                        row {
                            style: pill_style
                            canvas {
                                style: icon_style
                                painter: paint_check
                            }
                            text {
                                style: timer_style
                                { timer_lbl }
                            }
                        }
                    }
                } else {
                    view! {
                        row {
                            style: pill_style
                            canvas {
                                style: icon_style
                                painter: paint_check
                            }
                        }
                    }
                };
                Some(node)
            };
            (badge_opt, None, meta_line, a11y_suffix)
        }
        ThreadRunStatus::Failed => {
            let err_col: Color = lp.get_destructive();
            let badge_bg: Color =
                ThemeTokens::blend_over(err_col.with_alpha(HIST_BADGE_TINT_ALPHA), row_eff_bg);
            let badge_fg: Color = lp.readable_foreground_with(err_col, badge_bg);
            let icon_style: Style = style! {
                Width::Size(Length::Number(HIST_STATUS_ICON_PX))
                Height::Size(Length::Number(HIST_STATUS_ICON_PX))
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let paint_fail = move |bounds: Rect, dl: &mut DisplayList| {
                draw_app_icon_glyph(AppIconGlyph::Close, bounds, dl, badge_fg);
            };
            let pill_style: Style = style! {
                Width::Size(Length::FitContent)
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Paint::Background(badge_bg)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Space::Padding(Edges::new(2.5, 6.0, 2.5, 6.0))
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let badge_node: NodeId = view! {
                row {
                    style: pill_style
                    canvas {
                        style: icon_style
                        painter: paint_fail
                    }
                }
            };
            (Some(badge_node), None, meta_line, a11y_suffix)
        }
        ThreadRunStatus::Idle => (None, None, meta_line, a11y_suffix),
    }
}

/// Builds a crisp compact `PC · <pc_name>` accent pill badge for sidebar thread rows bound to a paired remote PC.
///
/// # Arguments
///
/// - `&str` - Display name of the paired remote PC.
/// - `Color` - Effective opaque resting background of the thread row for WCAG-safe contrast.
/// - `ThemePalette` - Active live theme palette.
/// - `AppLocale` - Active UI locale.
///
/// # Returns
///
/// - `NodeId` - Mounted compact accent pill badge node handle.
#[must_use]
fn build_remote_pc_thread_badge(
    pc_name: &str,
    row_eff_bg: Color,
    lp: ThemePalette,
    loc: AppLocale,
) -> NodeId {
    let pri_col: Color = lp.get_primary();
    let badge_bg: Color =
        ThemeTokens::blend_over(pri_col.with_alpha(HIST_BADGE_TINT_ALPHA), row_eff_bg);
    let badge_fg: Color = lp.readable_foreground_with(pri_col, badge_bg);
    let icon_style: Style = style! {
        Width::Size(Length::Number(HIST_STATUS_ICON_PX))
        Height::Size(Length::Number(HIST_STATUS_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_pc = move |bounds: Rect, dl: &mut DisplayList| {
        draw_remote_pc_monitor_icon(bounds, dl, badge_fg);
    };
    let txt_style: Style = style! {
        Text::Size(Length::Number(10.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(badge_fg)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let pill_style: Style = style! {
        Width::Size(Length::FitContent)
        Width::Max(Length::Number(HIST_REMOTE_BADGE_MAX_W_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(3.0))
        Paint::Background(badge_bg)
        Paint::Border(Border::new(1.0, pri_col.with_alpha(96)))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Space::Padding(Edges::new(1.5, 6.0, 1.5, 5.0))
        Flex::Shrink(FlexFactor::None)
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
    };
    let pc_prefix: &str = t(loc, I18N_KEY_COMMON_PC_PREFIX);
    let label_text: String = format!("{pc_prefix} · {pc_name}");
    view! {
        row {
            style: pill_style
            canvas {
                style: icon_style
                painter: paint_pc
            }
            text {
                style: txt_style
                { label_text }
            }
        }
    }
}

/// Compares two sidebar plugin view specifications in deterministic lexicographical order by localized display title.
///
/// # Arguments
///
/// - `&PluginViewSpec` - Left-hand sidebar plugin view specification.
/// - `&PluginViewSpec` - Right-hand sidebar plugin view specification.
/// - `AppLocale` - Active UI locale used to resolve visible titles.
///
/// # Returns
///
/// - `cmp::Ordering` - Case-insensitive lexicographical order tie-broken by exact title and view id.
#[must_use]
pub(crate) fn compare_sidebar_plugin_views(
    lhs: &PluginViewSpec,
    rhs: &PluginViewSpec,
    locale: AppLocale,
) -> cmp::Ordering {
    let lhs_title: String = localized_plugin_view_title(locale, lhs.get_id(), lhs.get_title());
    let rhs_title: String = localized_plugin_view_title(locale, rhs.get_id(), rhs.get_title());
    lhs_title
        .to_lowercase()
        .cmp(&rhs_title.to_lowercase())
        .then_with(|| lhs_title.cmp(&rhs_title))
        .then_with(|| lhs.get_id().cmp(rhs.get_id()))
}

/// Mounts a single interactive sidebar navigation row for a plugin view specification.
///
/// # Arguments
///
/// - `&PluginViewSpec` - Plugin view metadata rendered by this row.
/// - `AppLocale` - Active UI locale for resolving localized view titles.
/// - `bool` - Whether this view is currently active.
/// - `bool` - Whether compact touch sizing (`>= 44px`) should be applied.
/// - `ThemeTokens` - Active design tokens.
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive navigation row node handle.
#[must_use]
fn mount_sidebar_nav_item(
    view_spec: &PluginViewSpec,
    nav_loc: AppLocale,
    is_active: bool,
    is_compact: bool,
    live_tok: ThemeTokens,
    state: &AgentClientState,
) -> NodeId {
    let lp: ThemePalette = live_tok.get_palette();
    let lg: ThemeGeometry = live_tok.get_geometry();
    let target_vid: String = view_spec.get_id().clone();
    let icon_key: String = view_spec.get_icon().clone();
    let label_text: String =
        localized_plugin_view_title(nav_loc, &target_vid, view_spec.get_title());
    let idle_surf: SurfaceColors =
        lp.interaction_colors(InteractionRole::NavItem, is_active, false, false);
    let hov_surf: SurfaceColors =
        lp.interaction_colors(InteractionRole::NavItem, is_active, true, false);
    let press_surf: SurfaceColors =
        lp.interaction_colors(InteractionRole::NavItem, is_active, true, true);
    let row_bg: Color = idle_surf.get_bg();
    let txt_weight: FontWeight = if is_active {
        FontWeight::SemiBold
    } else {
        FontWeight::Normal
    };
    let base_fg: Color = idle_surf.get_fg();
    let row_h: f32 = if is_compact {
        HIST_TOUCH_TARGET_PX
    } else {
        lg.get_control_sm().max(32.0)
    };
    let row_r: f32 = lg.get_radius_md();
    let pill_bg: Color = if is_active {
        idle_surf.get_border()
    } else {
        COLOR_TRANSPARENT
    };
    let pill_style: Style = style! {
        Width::Size(Length::Number(3.5))
        Height::Size(Length::Number(18.0))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Paint::Background(pill_bg)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(row_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, 4.0))
        Paint::Radius(Length::Number(row_r))
        Paint::Background(row_bg)
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let icon_style: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_nav_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(live_tok).get_palette();
        let fg: Color = cur_pal
            .interaction_colors(InteractionRole::NavItem, is_active, false, false)
            .get_fg();
        draw_exquisite_icon_by_key(&icon_key, bounds, dl, fg);
    };
    let txt_style: Style = style! {
        Text::Size(Length::Number(13.5))
        Text::Weight(txt_weight)
        Text::Color(base_fg)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let st_click: AgentClientState = state.clone();
    let on_click = move |_: &Event| {
        st_click.exit_history_multi_select();
        st_click.select_plugin_view(&target_vid);
        st_click.close_overlay(OverlayLayer::TabletHistoryDrawer);
    };
    let nav_a11y: String = label_text.clone();
    let item: NodeId = view! {
        row {
            style: row_style
            role: A11yRole::Button
            a11y_label: nav_a11y
            on_click: on_click
            view {
                style: pill_style
            }
            canvas {
                style: icon_style
                painter: paint_nav_icon
            }
            text {
                style: txt_style
                { label_text }
            }
        }
    };
    attach_history_interactive_paint(
        item,
        row_bg,
        hov_surf.get_bg(),
        press_surf.get_bg(),
        Border::new(0.0, COLOR_TRANSPARENT),
        row_r,
    );
    item
}

/// Mounts a prominent `>= 44px` labeled sidebar footer button with vector icon, accessible label, and theme-aware hover feedback.
///
/// # Arguments
///
/// - `AppIconGlyph` - Leading vector icon glyph.
/// - `&'static str` - Visible localized button label.
/// - `&'static str` - Canonical accessibility label.
/// - `bool` - When `true`, renders with subtle primary surface emphasis.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click callback invoked when the footer button is activated.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive footer button node handle.
#[must_use]
fn mount_sidebar_footer_btn<F>(
    glyph: AppIconGlyph,
    label: &'static str,
    a11y_label: &'static str,
    emphasized: bool,
    live_tok: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let lp: ThemePalette = live_tok.get_palette();
    let lg: ThemeGeometry = live_tok.get_geometry();
    let role: InteractionRole = if emphasized {
        InteractionRole::SolidPrimary
    } else {
        InteractionRole::SecondarySurface
    };
    let idle_surf: SurfaceColors = lp.interaction_colors(role, false, false, false);
    let hov_surf: SurfaceColors = lp.interaction_colors(role, false, true, false);
    let press_surf: SurfaceColors = lp.interaction_colors(role, false, true, true);
    let bg_idle: Color = idle_surf.get_bg();
    let fg_col: Color = idle_surf.get_fg();
    let border: Border = Border::new(lg.get_border_width(), idle_surf.get_border());
    let radius: f32 = lg.get_radius_md();
    let btn_h: f32 = HIST_TOUCH_TARGET_PX;
    let icon_style: Style = style! {
        Width::Size(Length::Number(HIST_FOOTER_ICON_PX))
        Height::Size(Length::Number(HIST_FOOTER_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        draw_app_icon_glyph(glyph, bounds, dl, fg_col);
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg_col)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let btn_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Height::Size(Length::Number(btn_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM))
        Paint::Background(bg_idle)
        Paint::Border(Border::new(border.get_width(), border.get_color()))
        Paint::Radius(Length::Number(radius))
        Interact::Cursor(CursorIcon::Pointer)
    };
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_label.to_string()
            on_click: on_click
            canvas {
                style: icon_style
                painter: paint_icon
            }
            text {
                style: lbl_style
                { label }
            }
        }
    };
    attach_history_interactive_paint(
        btn,
        bg_idle,
        hov_surf.get_bg(),
        press_surf.get_bg(),
        border,
        radius,
    );
    btn
}

/// Maps a thread run status to an attention-priority rank for collapsed subtree status rollup dots.
///
/// # Arguments
///
/// - `ThreadRunStatus` - Candidate descendant thread run status.
///
/// # Returns
///
/// - `u8` - Priority rank (`3` = `AwaitingApproval`, `2` = `Running`, `1` = `Failed`, `0` = quiescent).
#[must_use]
fn subtree_rollup_priority(status: ThreadRunStatus) -> u8 {
    match status {
        ThreadRunStatus::AwaitingApproval => 3,
        ThreadRunStatus::Running => 2,
        ThreadRunStatus::Failed => 1,
        ThreadRunStatus::Completed | ThreadRunStatus::Idle => 0,
    }
}

/// Computes reachable descendant counts and highest-priority attention status bottom-up with memoization in O(N) total time and zero `String` allocations.
///
/// # Arguments
///
/// - `&'a str` - Parent thread identifier whose descendants are inspected.
/// - `&ThreadTreeFlattenContext<'a>` - Shared borrowed thread hierarchy and live status context.
/// - `usize` - Current recursion depth.
/// - `&mut HashSet<&'a str>` - Active recursion stack preventing cycles.
/// - `&mut HashMap<&'a str, (usize, Option<ThreadRunStatus>)>` - Memoized descendant summaries.
///
/// # Returns
///
/// - `(usize, Option<ThreadRunStatus>)` - Total descendant count and highest-priority attention status.
fn inspect_thread_descendants_memo<'a>(
    thread_id: &'a str,
    tree_ctx: &ThreadTreeFlattenContext<'a>,
    depth: usize,
    active_stack: &mut HashSet<&'a str>,
    memo: &mut HashMap<&'a str, (usize, Option<ThreadRunStatus>)>,
) -> (usize, Option<ThreadRunStatus>) {
    if depth >= HIST_SUBTREE_MAX_DEPTH {
        return (0, None);
    }
    if let Some(&cached) = memo.get(thread_id) {
        return cached;
    }
    let threads: &'a [ThreadSidebarRowMeta] = tree_ctx.get_threads();
    let children_by_parent: &'a HashMap<&'a str, Vec<usize>> = tree_ctx.get_children_by_parent();
    let run_struct: &'a BTreeMap<String, (ThreadRunStatus, usize)> = tree_ctx.get_run_struct();
    let Some(children) = children_by_parent.get(thread_id) else {
        let _: Option<(usize, Option<ThreadRunStatus>)> = memo.insert(thread_id, (0, None));
        return (0, None);
    };
    let mut total: usize = 0;
    let mut best_status: Option<ThreadRunStatus> = None;
    let mut best_rank: u8 = 0;
    for &child_idx in children.iter() {
        let Some(child) = threads.get(child_idx) else {
            continue;
        };
        let cid: &'a str = child.get_id().as_str();
        if !active_stack.insert(cid) {
            continue;
        }
        total = total.saturating_add(1);
        let child_status: ThreadRunStatus = run_struct
            .get(cid)
            .map(|(st, _): &(ThreadRunStatus, usize)| *st)
            .unwrap_or_else(|| child.get_last_run_status());
        let child_rank: u8 = subtree_rollup_priority(child_status);
        if child_rank > best_rank {
            best_rank = child_rank;
            best_status = Some(child_status);
        }
        let (sub_count, sub_status): (usize, Option<ThreadRunStatus>) =
            inspect_thread_descendants_memo(
                cid,
                tree_ctx,
                depth.saturating_add(1),
                active_stack,
                memo,
            );
        let _: bool = active_stack.remove(cid);
        total = total.saturating_add(sub_count);
        if let Some(st) = sub_status {
            let sub_rank: u8 = subtree_rollup_priority(st);
            if sub_rank > best_rank {
                best_rank = sub_rank;
                best_status = Some(st);
            }
        }
    }
    let summary: (usize, Option<ThreadRunStatus>) = (total, best_status);
    let _: Option<(usize, Option<ThreadRunStatus>)> = memo.insert(thread_id, summary);
    summary
}

/// Flattens a root thread and its currently expanded sub-agent descendants in depth-first order with continuous rail metadata using borrowed `&str` keys and memoized O(N) descendant summaries.
///
/// # Arguments
///
/// - `usize` - Index of the thread metadata node inside `tree_ctx`.
/// - `(usize, bool)` - Tuple of `(depth, is_last_sibling)` for this node.
/// - `&ThreadTreeFlattenContext<'a>` - Shared read-only thread hierarchy and live status context.
/// - `&[(bool, bool)]` - Ancestor rail continuation flags for levels above this node.
/// - `&mut HashSet<&'a str>` - Borrowed visited thread identifiers guarding against cycles.
/// - `&mut HashMap<&'a str, (usize, Option<ThreadRunStatus>)>` - Memoized descendant count and rollup cache.
/// - `&mut Vec<FlattenedThreadTreeRow>` - Destination flattened tree rows.
fn flatten_thread_subtree<'a>(
    entry_index: usize,
    pos_info: (usize, bool),
    tree_ctx: &ThreadTreeFlattenContext<'a>,
    ancestor_rails: &[(bool, bool)],
    visited: &mut HashSet<&'a str>,
    desc_memo: &mut HashMap<&'a str, (usize, Option<ThreadRunStatus>)>,
    out: &mut Vec<FlattenedThreadTreeRow>,
) {
    let (depth, is_last_sibling): (usize, bool) = pos_info;
    let threads: &'a [ThreadSidebarRowMeta] = tree_ctx.get_threads();
    let children_by_parent: &'a HashMap<&'a str, Vec<usize>> = tree_ctx.get_children_by_parent();
    let expanded: &BTreeSet<String> = tree_ctx.get_expanded();
    let active_ancestors: &HashSet<&'a str> = tree_ctx.get_active_ancestors();
    let Some(entry) = threads.get(entry_index) else {
        return;
    };
    let tid: &'a str = entry.get_id().as_str();
    if !visited.insert(tid) {
        return;
    }
    let mut active_stack: HashSet<&'a str> = HashSet::new();
    let _: bool = active_stack.insert(tid);
    let (descendant_count, rollup_opt): (usize, Option<ThreadRunStatus>) =
        inspect_thread_descendants_memo(tid, tree_ctx, depth, &mut active_stack, desc_memo);
    let is_expanded: bool = descendant_count > 0 && expanded.contains(tid);
    let is_on_active_path: bool = active_ancestors.contains(tid);
    let collapsed_rollup_status: Option<ThreadRunStatus> =
        if is_expanded { None } else { rollup_opt };
    let mut row: FlattenedThreadTreeRow = FlattenedThreadTreeRow::new(
        entry_index,
        depth,
        descendant_count,
        is_expanded,
        is_last_sibling,
        is_on_active_path,
    );
    let _: &mut FlattenedThreadTreeRow = row
        .set_ancestor_rails(ancestor_rails.to_vec())
        .set_collapsed_rollup_status(collapsed_rollup_status);
    out.push(row);
    if !is_expanded || depth >= HIST_SUBTREE_MAX_DEPTH {
        return;
    }
    if let Some(children) = children_by_parent.get(tid) {
        let child_len: usize = children.len();
        let mut next_rails: Vec<(bool, bool)> = Vec::with_capacity(ancestor_rails.len() + 1);
        next_rails.extend_from_slice(ancestor_rails);
        if depth > 0 {
            next_rails.push((!is_last_sibling, is_on_active_path));
        }
        for (c_idx, &child_entry_idx) in children.iter().enumerate() {
            let child_is_last: bool = c_idx + 1 == child_len;
            flatten_thread_subtree(
                child_entry_idx,
                (depth.saturating_add(1), child_is_last),
                tree_ctx,
                &next_rails,
                visited,
                desc_memo,
                out,
            );
        }
    }
}

/// Paints continuous VS-Code-style `1px` ancestor tree rails and a smooth `├`/`└` elbow for a nested sidebar sub-session row.
///
/// # Arguments
///
/// - `usize` - Visual tree nesting depth (`>= 1`).
/// - `bool` - `true` when this row is the last sibling under its parent (terminates rail at midpoint).
/// - `bool` - `true` when this row lies along the active thread ancestor path.
/// - `&[(bool, bool)]` - Ancestor rail flags `(continues_below, is_active_ancestor)` for columns `0..(depth - 1)`.
/// - `Rect` - Gutter canvas bounding rectangle in logical pixels.
/// - `&mut DisplayList` - Target GPU display list.
/// - `ThemePalette` - Active resolved theme palette.
fn draw_sidebar_tree_rail_gutter(
    depth: usize,
    is_last_sibling: bool,
    is_on_active_path: bool,
    ancestor_rails: &[(bool, bool)],
    bounds: Rect,
    dl: &mut DisplayList,
    pal: ThemePalette,
) {
    if depth == 0 || bounds.get_width() < 4.0 || bounds.get_height() < 4.0 {
        return;
    }
    let vis_depth: usize = depth.min(HIST_SUBTREE_MAX_INDENT_LEVELS);
    let top_y: f32 = bounds.get_y();
    let bot_y: f32 = bounds.get_y() + bounds.get_height();
    let mid_y: f32 = top_y + bounds.get_height() * 0.5;
    let sw: f32 = HIST_SUBTREE_RAIL_STROKE_PX;
    let base_col: Color = pal.get_border();
    let active_col: Color = pal.get_primary();
    for (col_idx, &(continues_below, is_active_anc)) in ancestor_rails
        .iter()
        .take(vis_depth.saturating_sub(1))
        .enumerate()
    {
        if !continues_below {
            continue;
        }
        let rail_x: f32 =
            bounds.get_x() + SPACE_SM + (col_idx as f32) * HIST_SUBTREE_INDENT_STEP_PX + 4.0;
        let col: Color = if is_active_anc { active_col } else { base_col };
        dl.push(DrawCommand::Line {
            from: Point::new(rail_x, top_y),
            to: Point::new(rail_x, bot_y),
            color: col,
            width: sw,
        });
    }
    let own_col_idx: usize = vis_depth.saturating_sub(1);
    let own_x: f32 =
        bounds.get_x() + SPACE_SM + (own_col_idx as f32) * HIST_SUBTREE_INDENT_STEP_PX + 4.0;
    let end_x: f32 = (bounds.get_x() + bounds.get_width() - 2.0).max(own_x + 4.0);
    let curve_r: f32 = HIST_SUBTREE_RAIL_CURVE_R_PX
        .min((end_x - own_x) * 0.55)
        .min((mid_y - top_y).max(1.5));
    let own_col: Color = if is_on_active_path {
        active_col
    } else {
        base_col
    };
    let elbow_top_y: f32 = (mid_y - curve_r).max(top_y);
    if elbow_top_y > top_y {
        dl.push(DrawCommand::Line {
            from: Point::new(own_x, top_y),
            to: Point::new(own_x, elbow_top_y),
            color: own_col,
            width: sw,
        });
    }
    if !is_last_sibling && bot_y > elbow_top_y {
        dl.push(DrawCommand::Line {
            from: Point::new(own_x, elbow_top_y),
            to: Point::new(own_x, bot_y),
            color: base_col,
            width: sw,
        });
    }
    let arc_cx: f32 = own_x + curve_r;
    let arc_cy: f32 = elbow_top_y;
    let arc_segs: usize = 4;
    for step in 0..arc_segs {
        let a0: f32 = PI - (PI * 0.5) * (step as f32 / arc_segs as f32);
        let a1: f32 = PI - (PI * 0.5) * ((step + 1) as f32 / arc_segs as f32);
        dl.push(DrawCommand::Line {
            from: Point::new(arc_cx + curve_r * a0.cos(), arc_cy + curve_r * a0.sin()),
            to: Point::new(arc_cx + curve_r * a1.cos(), arc_cy + curve_r * a1.sin()),
            color: own_col,
            width: sw,
        });
    }
    if end_x > arc_cx {
        dl.push(DrawCommand::Line {
            from: Point::new(arc_cx, mid_y),
            to: Point::new(end_x, mid_y),
            color: own_col,
            width: sw,
        });
    }
}

/// Builds the right-aligned clickable subtree pill toggle with vector chevron, descendant count, collapsed status rollup dot, and stopped event bubbling.
///
/// # Arguments
///
/// - `String` - Parent thread identifier toggled on click.
/// - `(bool, usize, Option<ThreadRunStatus>)` - Tuple of `(is_expanded, descendant_count, collapsed_rollup)`.
/// - `Color` - Effective opaque resting background of the enclosing row for WCAG contrast.
/// - `AppLocale` - Active UI locale for accessible expand/collapse copy.
/// - `ThemeTokens` - Active resolved design tokens.
/// - `AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive subtree toggle pill node with event bubbling stopped.
fn build_subtree_toggle_pill(
    thread_id: String,
    pill_state: (bool, usize, Option<ThreadRunStatus>),
    row_eff_bg: Color,
    locale: AppLocale,
    tokens: ThemeTokens,
    state: AgentClientState,
) -> NodeId {
    let (is_expanded, descendant_count, collapsed_rollup): (bool, usize, Option<ThreadRunStatus>) =
        pill_state;
    let lp: ThemePalette = tokens.get_palette();
    let lg: ThemeGeometry = tokens.get_geometry();
    let pill_bg: Color = if is_expanded {
        ThemeTokens::blend_over(lp.get_primary().with_alpha(26), row_eff_bg)
    } else {
        ThemeTokens::blend_over(lp.get_muted().with_alpha(180), row_eff_bg)
    };
    let pill_fg: Color = if is_expanded {
        lp.readable_foreground_with(lp.get_primary(), pill_bg)
    } else {
        lp.readable_foreground_with(lp.get_foreground(), pill_bg)
    };
    let pill_border: Border = Border::new(
        lg.get_border_width(),
        if is_expanded {
            lp.get_primary().with_alpha(96)
        } else {
            lp.get_border()
        },
    );
    let hover_bg: Color = ThemeTokens::blend_over(lp.get_primary().with_alpha(38), row_eff_bg);
    let press_bg: Color = ThemeTokens::blend_over(lp.get_primary().with_alpha(54), row_eff_bg);
    let btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(HIST_SUBTREE_PILL_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(3.5))
        Space::Padding(Edges::new(0.0, 7.0, 0.0, 6.0))
        Flex::Shrink(FlexFactor::None)
        Paint::Background(pill_bg)
        Paint::Border(Border::new(pill_border.get_width(), pill_border.get_color()))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::Cursor(CursorIcon::Pointer)
        Interact::StopEvent(Toggle::On)
    };
    let icon_style: Style = style! {
        Width::Size(Length::Number(10.0))
        Height::Size(Length::Number(10.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_chevron = move |bounds: Rect, dl: &mut DisplayList| {
        EuvIcon::draw_disclosure_chevron(is_expanded, bounds, dl, pill_fg);
    };
    let count_lbl_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(10.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pill_fg)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let rollup_dot_opt: Option<NodeId> = collapsed_rollup.and_then(|st: ThreadRunStatus| {
        let dot_col: Color = match st {
            ThreadRunStatus::AwaitingApproval => lp.get_warning(),
            ThreadRunStatus::Running => lp.get_primary(),
            ThreadRunStatus::Failed => lp.get_destructive(),
            ThreadRunStatus::Completed | ThreadRunStatus::Idle => return None,
        };
        let dot_style: Style = style! {
            Width::Size(Length::Number(HIST_SUBTREE_DOT_SIZE_PX))
            Height::Size(Length::Number(HIST_SUBTREE_DOT_SIZE_PX))
            Paint::Background(dot_col)
            Paint::Radius(Length::Number(RADIUS_PILL))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        Some(view! {
            view {
                style: dot_style
            }
        })
    });
    let tid_click: String = thread_id;
    let st_click: AgentClientState = state;
    let count_str: String = descendant_count.to_string();
    let count_badge_text: String = format!("+{descendant_count}");
    let a11y_key: &str = if is_expanded {
        I18N_KEY_HISTORY_COLLAPSE_SUBAGENTS
    } else {
        I18N_KEY_HISTORY_EXPAND_SUBAGENTS
    };
    let a11y_text: String = t_replace(locale, a11y_key, &[(I18N_PH_COUNT, count_str.as_str())]);
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_text
            on_click: move |_: &Event| {
                st_click.toggle_thread_subtree_expanded(&tid_click);
            }
            if let Some(dot_node) = rollup_dot_opt {
                { dot_node }
            }
            canvas {
                style: icon_style
                painter: paint_chevron
            }
            text {
                style: count_lbl_style
                { count_badge_text }
            }
        }
    };
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn)
                && let Some(props) = node.get_mut_a11y().as_mut()
            {
                let _: &mut A11yProps = props.set_expanded(Some(is_expanded));
            }
        },
        (),
    );
    attach_history_interactive_paint(btn, pill_bg, hover_bg, press_bg, pill_border, RADIUS_PILL);
    btn
}

/// Mounts the left Codex Conversation History sidebar pane with a focused Threads list, collapsible Tools group, and clear Settings access.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted left conversation history sidebar column handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_history_pane(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        HistoryPane {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the conversation history sidebar pane backing [`HistoryPane`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active theme tokens snapshot.
///
/// # Returns
///
/// - `NodeId` - Mounted root scene node handle.
#[must_use]
pub(crate) fn render_history_pane(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let st_new: AgentClientState = state.clone();
    let on_new = move |_: &Event| {
        st_new.exit_history_multi_select();
        st_new.request_new_chat_from_plus_button();
        if !st_new.get_new_chat_target_picker_open().get_untracked() {
            st_new.close_overlay(OverlayLayer::TabletHistoryDrawer);
        }
    };
    let new_loc: AppLocale = state.active_locale_untracked();
    let new_btn: NodeId = mount_icon_action_btn(
        AppIconGlyph::Plus,
        t(new_loc, I18N_KEY_SIDEBAR_NEW_THREAD),
        SHELL_ICON_BTN_SIZE_PX,
        init_tok,
        on_new,
    );
    let ws_path_sig: Signal<String> = state.get_workspace_path();
    let locale_brand_sig: Signal<AppLocale> = state.get_active_locale();
    let st_brand: AgentClientState = state.clone();
    let build_brand_name = move || -> Vec<NodeId> {
        let _ws_path: String = ws_path_sig.get();
        let brand_loc: AppLocale = locale_brand_sig.get();
        let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cp: ThemePalette = cur_tok.get_palette();
        let cg: ThemeGeometry = cur_tok.get_geometry();
        let ws_name: String = st_brand.workspace_display_name(brand_loc);
        let folder_icon_style: Style = style! {
            Width::Size(Length::Number(HIST_BRAND_ICON_PX))
            Height::Size(Length::Number(HIST_BRAND_ICON_PX))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let folder_color: Color = cp.get_primary();
        let paint_folder = move |bounds: Rect, dl: &mut DisplayList| {
            draw_exquisite_icon_by_key(ICON_KEY_FILES, bounds, dl, folder_color);
        };
        let brand_style: Style = style! {
            Text::Size(Length::Number(cg.get_font_body()))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(cp.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
        };
        let brand_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
        };
        let brand_row: NodeId = view! {
            row {
                style: brand_row_style
                canvas {
                    style: folder_icon_style
                    painter: paint_folder
                }
                text {
                    style: brand_style
                    { ws_name }
                }
            }
        };
        mark_history_nodes_theme_owned(&[brand_row]);
        vec![brand_row]
    };
    let brand_host_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let top_header_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(SPACE_SM, SPACE_SM, SPACE_SM, SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let top_header: NodeId = view! {
        row {
            style: top_header_style
            row {
                style: brand_host_style
                bind_children: build_brand_name
            }
            { new_btn }
        }
    };
    let hist_loc: AppLocale = state.active_locale_untracked();
    let locale_ws_head_sig: Signal<AppLocale> = state.get_active_locale();
    let build_ws_label = move || -> Vec<NodeId> {
        let ws_loc: AppLocale = locale_ws_head_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let ws_lbl_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_muted_foreground())
            Space::Padding(Edges::new(SPACE_XS, SPACE_SM, 4.0, SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        };
        let ws_title: &str = t(ws_loc, I18N_KEY_SIDEBAR_WORKSPACE);
        let lbl: NodeId = view! {
            text {
                style: ws_lbl_style
                { ws_title }
            }
        };
        mark_history_nodes_theme_owned(&[lbl]);
        vec![lbl]
    };
    let sec_ws_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let sec_label_node: NodeId = view! {
        column {
            style: sec_ws_host_style
            bind_children: build_ws_label
        }
    };
    let active_vid_sig: Signal<String> = state.get_active_plugin_view_id();
    let snaps_nav_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let prefs_nav_sig: Signal<UserPreferences> = state.get_user_preferences();
    let locale_nav_sig: Signal<AppLocale> = state.get_active_locale();
    let vp_size_sig: Signal<Size> = Context::current().get_viewport_size();
    let vp_nav_sig: Signal<WorkspaceViewportMode> = Signal::new(
        AgentClientState::classify_viewport(vp_size_sig.get_untracked().get_width()),
    );
    let st_nav: AgentClientState = state.clone();
    let build_nav_rows = move || -> Vec<NodeId> {
        let nav_loc: AppLocale = locale_nav_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let is_compact: bool = vp_nav_sig.get() == WorkspaceViewportMode::Mobile;
        let active_vid: String = active_vid_sig.get();
        let snaps: Vec<PluginStatusSnapshot> = snaps_nav_sig.get();
        prefs_nav_sig.track();
        let mut seen_ids: BTreeSet<String> = BTreeSet::new();
        let mut nav_views: Vec<PluginViewSpec> = Vec::new();
        for snap in snaps.iter() {
            if !snap.get_enabled() {
                continue;
            }
            for view_spec in snap.get_manifest().get_views().iter() {
                let vid: &str = view_spec.get_id().as_str();
                if (vid == VIEW_ID_CORE_CHAT || vid == VIEW_ID_CORE_PLUGINS)
                    && seen_ids.insert(vid.to_string())
                {
                    nav_views.push(view_spec.clone());
                }
            }
        }
        for pinned_view in st_nav.pinned_sidebar_plugin_views().into_iter() {
            if seen_ids.insert(pinned_view.get_id().clone()) {
                nav_views.push(pinned_view);
            }
        }
        nav_views.sort_by(|a: &PluginViewSpec, b: &PluginViewSpec| {
            let rank: fn(&str) -> u8 = |id: &str| -> u8 {
                if id == VIEW_ID_CORE_CHAT {
                    0
                } else if id == VIEW_ID_CORE_PLUGINS {
                    1
                } else {
                    2
                }
            };
            rank(a.get_id().as_str())
                .cmp(&rank(b.get_id().as_str()))
                .then_with(|| compare_sidebar_plugin_views(a, b, nav_loc))
        });
        let mut nodes: Vec<NodeId> = Vec::with_capacity(nav_views.len());
        for view_spec in nav_views.iter() {
            let is_active: bool = active_vid.as_str() == view_spec.get_id().as_str();
            nodes.push(mount_sidebar_nav_item(
                view_spec, nav_loc, is_active, is_compact, live_tok, &st_nav,
            ));
        }
        mark_history_nodes_theme_owned(&nodes);
        nodes
    };
    let nav_list_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Height::Max(Length::Percent(HIST_WORKSPACE_MAX_HEIGHT_PCT))
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::None)
        Flex::Shrink(FlexFactor::One)
        Space::Gap(Length::Number(2.0))
        Space::Padding(Edges::new(0.0, 6.0, SPACE_XS, 6.0))
        Layout::Overflow(Overflow::Hidden)
    };
    let nav_scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Auto)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::One)
        Layout::Overflow(Overflow::Scroll)
    };
    let hist_right_gutter: f32 = if state.active_device_platform().is_mobile() {
        0.0
    } else {
        DESKTOP_SCROLLBAR_GUTTER_PX
    };
    let nav_rows_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Space::Padding(Edges::new(0.0, hist_right_gutter, 0.0, 0.0))
        Flex::Shrink(FlexFactor::None)
    };
    let mut nav_scroll_node: NodeId = NodeId::default();
    let nav_section: NodeId = view! {
        column {
            style: nav_list_style
            { sec_label_node }
            scroll {
                node_ref: nav_scroll_node
                style: nav_scroll_style
                a11y_label: t(hist_loc, I18N_KEY_HISTORY_A11Y_WORKSPACE_SCROLL).to_string()
                column {
                    style: nav_rows_host_style
                    bind_children: build_nav_rows
                }
            }
        }
    };
    let mid_divider: NodeId = view! {
        EuvDivider {
            tokens: init_tok
        }
    };
    let multi_select_sig: Signal<bool> = state.get_history_multi_select();
    let selected_ids_sig: Signal<BTreeSet<String>> = state.get_history_selected_ids();
    let locale_head_sig: Signal<AppLocale> = state.get_active_locale();
    let threads_head_sig: Signal<Vec<AgentConversationThread>> = state.get_threads();
    let expanded_head_sig: Signal<BTreeSet<String>> = state.get_expanded_thread_subtrees();
    let st_head: AgentClientState = state.clone();
    let build_threads_heading = move || -> Vec<NodeId> {
        let head_loc: AppLocale = locale_head_sig.get();
        let is_ms: bool = multi_select_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let expanded_set: BTreeSet<String> = expanded_head_sig.get();
        let parent_ids: BTreeSet<String> =
            threads_head_sig.with_ref(|items: &Vec<AgentConversationThread>| -> BTreeSet<String> {
                let known: BTreeSet<&str> = items
                    .iter()
                    .map(|item: &AgentConversationThread| item.get_id().as_str())
                    .collect();
                let mut parents: BTreeSet<String> = BTreeSet::new();
                for item in items.iter() {
                    if let Some(pid) = item.try_get_parent_thread_id()
                        && known.contains(pid.as_str())
                        && pid.as_str() != item.get_id().as_str()
                    {
                        let _: bool = parents.insert(pid.clone());
                    }
                }
                parents
            });
        let heading_txt_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Clip)
            Flex::Shrink(FlexFactor::None)
        };
        let heading_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(6.0))
            Space::Padding(Edges::new(SPACE_XS, SPACE_SM, 4.0, SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        };
        let toggle_all_opt: Option<NodeId> = if !is_ms && !parent_ids.is_empty() {
            let all_expanded: bool = parent_ids
                .iter()
                .all(|pid: &String| expanded_set.contains(pid.as_str()));
            let lbl_text: &str = if all_expanded {
                t(head_loc, I18N_KEY_HISTORY_COLLAPSE_ALL)
            } else {
                t(head_loc, I18N_KEY_HISTORY_EXPAND_ALL)
            };
            let idle_surf: SurfaceColors =
                lp.interaction_colors(InteractionRole::GhostSurface, false, false, false);
            let hov_surf: SurfaceColors =
                lp.interaction_colors(InteractionRole::GhostSurface, false, true, false);
            let press_surf: SurfaceColors =
                lp.interaction_colors(InteractionRole::GhostSurface, false, true, true);
            let btn_rad: f32 = lg.get_radius_sm();
            let btn_style: Style = style! {
                Width::Size(Length::FitContent)
                Height::Size(Length::Number(20.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::new(0.0, 6.0, 0.0, 6.0))
                Paint::Background(idle_surf.get_bg())
                Paint::Radius(Length::Number(btn_rad))
                Flex::Shrink(FlexFactor::None)
                Interact::Cursor(CursorIcon::Pointer)
            };
            let txt_style: Style = style! {
                Text::Size(Length::Number(10.5))
                Text::Weight(FontWeight::Medium)
                Text::Color(lp.get_muted_foreground())
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let st_toggle_all: AgentClientState = st_head.clone();
            let a11y_lbl: String = lbl_text.to_string();
            let btn: NodeId = view! {
                row {
                    style: btn_style
                    role: A11yRole::Button
                    a11y_label: a11y_lbl
                    on_click: move |_: &Event| {
                        if all_expanded {
                            st_toggle_all.collapse_all_thread_subtrees();
                        } else {
                            st_toggle_all.expand_all_thread_subtrees();
                        }
                    }
                    text {
                        style: txt_style
                        { lbl_text }
                    }
                }
            };
            attach_history_interactive_paint(
                btn,
                idle_surf.get_bg(),
                hov_surf.get_bg(),
                press_surf.get_bg(),
                Border::new(0.0, COLOR_TRANSPARENT),
                btn_rad,
            );
            Some(btn)
        } else {
            None
        };
        let sec_threads_title: &str = t(head_loc, I18N_KEY_SIDEBAR_THREADS);
        let heading_row: NodeId = view! {
            row {
                style: heading_row_style
                text {
                    style: heading_txt_style
                    { sec_threads_title }
                }
                if let Some(toggle_all_btn) = toggle_all_opt {
                    { toggle_all_btn }
                }
            }
        };
        mark_history_nodes_theme_owned(&[heading_row]);
        vec![heading_row]
    };
    let threads_heading_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let threads_heading_host: NodeId = view! {
        column {
            style: threads_heading_host_style
            bind_children: build_threads_heading
        }
    };
    let threads_bar_sig: Signal<Vec<AgentConversationThread>> = state.get_threads();
    let locale_bar_sig: Signal<AppLocale> = state.get_active_locale();
    let st_bar: AgentClientState = state.clone();
    let build_multi_select_toolbar = move || -> Vec<NodeId> {
        let is_ms: bool = multi_select_sig.get();
        if !is_ms {
            return Vec::new();
        }
        let bar_loc: AppLocale = locale_bar_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let selected: BTreeSet<String> = selected_ids_sig.get();
        let selected_count: usize = selected.len();
        let all_selected: bool =
            threads_bar_sig.with_ref(|threads: &Vec<AgentConversationThread>| {
                !threads.is_empty()
                    && threads.iter().all(|item: &AgentConversationThread| {
                        selected.contains(item.get_id().as_str())
                    })
            });
        let count_text: String = format_history_count_label(
            t(bar_loc, I18N_KEY_HISTORY_MULTI_SELECTED_COUNT),
            selected_count,
        );
        let cancel_text: String = t(bar_loc, I18N_KEY_HISTORY_CANCEL_SELECT).to_string();
        let select_all_text: String = if all_selected {
            t(bar_loc, I18N_KEY_HISTORY_DESELECT_ALL).to_string()
        } else {
            t(bar_loc, I18N_KEY_HISTORY_SELECT_ALL).to_string()
        };
        let delete_text: String = format_history_count_label(
            t(bar_loc, I18N_KEY_HISTORY_DELETE_SELECTED),
            selected_count,
        );
        let st_cancel: AgentClientState = st_bar.clone();
        let cancel_btn: NodeId = view! {
            EuvButton {
                label: cancel_text
                tokens: live_tok
                ghost()
                small()
                on_click: move |_: &Event| {
                    st_cancel.exit_history_multi_select();
                }
            }
        };
        let st_all: AgentClientState = st_bar.clone();
        let select_all_btn: NodeId = view! {
            EuvButton {
                label: select_all_text
                tokens: live_tok
                outline()
                small()
                fill(true)
                on_click: move |_: &Event| {
                    st_all.toggle_history_select_all();
                }
            }
        };
        let st_del: AgentClientState = st_bar.clone();
        let delete_btn: NodeId = view! {
            EuvButton {
                label: delete_text
                tokens: live_tok
                destructive()
                small()
                fill(true)
                disabled: selected_count == 0
                on_click: move |_: &Event| {
                    let _: usize = st_del.delete_selected_history_threads();
                }
            }
        };
        let bar_bg: Color = ThemeTokens::blend_over(
            lp.get_primary().with_alpha(HIST_TOOLBAR_BG_ALPHA),
            lp.get_card(),
        );
        let count_fg: Color = lp.readable_foreground_with(lp.get_foreground(), bar_bg);
        let count_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(count_fg)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let top_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(4.0))
        };
        let actions_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let bar_card_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(6.0))
            Space::Padding(Edges::new(6.0, SPACE_SM, 6.0, SPACE_SM))
            Paint::Background(bar_bg)
            Paint::Border(Border::new(lg.get_border_width().max(1.0), lp.get_border()))
            Paint::Radius(Length::Number(lg.get_radius_md()))
            Flex::Shrink(FlexFactor::None)
        };
        let bar_wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::new(0.0, 6.0, 4.0, 6.0))
            Flex::Shrink(FlexFactor::None)
        };
        let bar_wrap: NodeId = view! {
            column {
                style: bar_wrap_style
                column {
                    style: bar_card_style
                    row {
                        style: top_row_style
                        text {
                            style: count_style
                            { count_text }
                        }
                        { cancel_btn }
                    }
                    row {
                        style: actions_row_style
                        { select_all_btn }
                        { delete_btn }
                    }
                }
            }
        };
        mark_history_nodes_theme_owned(&[bar_wrap]);
        vec![bar_wrap]
    };
    let multi_select_bar_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let multi_select_bar_host: NodeId = view! {
        column {
            style: multi_select_bar_host_style
            bind_children: build_multi_select_toolbar
        }
    };
    let long_press_consumed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let hold_timer_id: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let hold_gen: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let hold_thread: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let consumed_list: Rc<Cell<bool>> = Rc::clone(&long_press_consumed);
    let timer_list: Rc<Cell<u64>> = Rc::clone(&hold_timer_id);
    let gen_list: Rc<Cell<u64>> = Rc::clone(&hold_gen);
    let thread_list: Rc<RefCell<Option<String>>> = Rc::clone(&hold_thread);
    let ctx_menu_sig: Signal<Option<(String, Point)>> = state.get_history_context_menu();
    let ctx_menu_rendered_tid: Signal<Option<String>> = Signal::new(None);
    let threads_sig: Signal<Vec<AgentConversationThread>> = state.get_threads();
    let active_id_sig: Signal<String> = state.get_active_thread_id();
    let run_states_sig: Signal<BTreeMap<String, ThreadSidebarRuntime>> =
        state.get_thread_run_states();
    let run_struct_memo: Memo<BTreeMap<String, (ThreadRunStatus, usize)>> = Memo::new(move || {
        run_states_sig.with_ref(|map: &BTreeMap<String, ThreadSidebarRuntime>| {
            map.iter()
                .map(|(tid, rt): (&String, &ThreadSidebarRuntime)| {
                    (
                        tid.clone(),
                        (rt.get_status(), rt.get_pending_approval_count()),
                    )
                })
                .collect()
        })
    });
    let thread_meta_memo: Memo<Vec<ThreadSidebarRowMeta>> = Memo::new(move || {
        threads_sig.with_ref(|items: &Vec<AgentConversationThread>| {
            items
                .iter()
                .map(|item: &AgentConversationThread| {
                    let mut meta: ThreadSidebarRowMeta = ThreadSidebarRowMeta::new(
                        item.get_id().clone(),
                        item.get_title().clone(),
                        item.get_updated_at().clone(),
                        item.get_messages().len(),
                        item.get_last_run_status(),
                        item.get_last_run_duration_secs(),
                        item.get_execution_target().clone(),
                    );
                    let _: &mut ThreadSidebarRowMeta = meta
                        .set_parent_thread_id(item.try_get_parent_thread_id().clone())
                        .set_subagent_name(item.try_get_subagent_name().clone());
                    meta
                })
                .collect()
        })
    });
    let locale_list_sig: Signal<AppLocale> = state.get_active_locale();
    let expanded_subtrees_sig: Signal<BTreeSet<String>> = state.get_expanded_thread_subtrees();
    let mounted_row_visuals: Rc<RefCell<HashMap<String, HistoryRowVisuals>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let mounted_row_visuals_build: Rc<RefCell<HashMap<String, HistoryRowVisuals>>> =
        Rc::clone(&mounted_row_visuals);
    let prev_active_tid: Rc<RefCell<String>> = Rc::new(RefCell::new(active_id_sig.get_untracked()));
    let prev_active_tid_build: Rc<RefCell<String>> = Rc::clone(&prev_active_tid);
    let st_list: AgentClientState = state.clone();
    let build_thread_rows = move || -> Vec<NodeId> {
        let list_loc: AppLocale = locale_list_sig.get();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let threads: Vec<ThreadSidebarRowMeta> = thread_meta_memo.get();
        let active_id: String = active_id_sig.get_untracked();
        if let Ok(mut prev_slot) = prev_active_tid_build.try_borrow_mut() {
            *prev_slot = active_id.clone();
        }
        let expanded_subtrees: BTreeSet<String> = expanded_subtrees_sig.get();
        let run_struct: BTreeMap<String, (ThreadRunStatus, usize)> = run_struct_memo.get();
        let run_states_snap: BTreeMap<String, ThreadSidebarRuntime> =
            run_states_sig.get_untracked();
        let is_multi_select: bool = multi_select_sig.get();
        let selected_ids: BTreeSet<String> = selected_ids_sig.get();
        if threads.is_empty() {
            if let Ok(mut map) = mounted_row_visuals_build.try_borrow_mut() {
                map.clear();
            }
            let empty_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(lp.get_muted_foreground())
                Space::Padding(Edges::all(SPACE_SM))
            };
            let empty_lbl: &str = t(list_loc, I18N_KEY_SIDEBAR_EMPTY_THREADS);
            let empty_node: NodeId = view! {
                text {
                    style: empty_style
                    { empty_lbl }
                }
            };
            mark_history_nodes_theme_owned(&[empty_node]);
            return vec![empty_node];
        }
        let known_ids: HashSet<&str> = threads
            .iter()
            .map(|entry: &ThreadSidebarRowMeta| entry.get_id().as_str())
            .collect();
        let index_by_id: HashMap<&str, usize> = threads
            .iter()
            .enumerate()
            .map(|(idx, entry): (usize, &ThreadSidebarRowMeta)| (entry.get_id().as_str(), idx))
            .collect();
        let mut active_ancestors: HashSet<&str> = HashSet::new();
        {
            let mut cursor: &str = active_id.as_str();
            while active_ancestors.insert(cursor) {
                let parent_opt: Option<&str> = index_by_id
                    .get(cursor)
                    .and_then(|&idx: &usize| threads.get(idx))
                    .and_then(|t: &ThreadSidebarRowMeta| t.try_get_parent_thread_id().as_deref());
                let Some(pid) = parent_opt else {
                    break;
                };
                if !known_ids.contains(pid) || pid == cursor {
                    break;
                }
                cursor = pid;
            }
        }
        let mut children_by_parent: HashMap<&str, Vec<usize>> = HashMap::new();
        for (idx, entry) in threads.iter().enumerate() {
            if let Some(pid) = entry.try_get_parent_thread_id()
                && known_ids.contains(pid.as_str())
                && pid.as_str() != entry.get_id().as_str()
            {
                children_by_parent
                    .entry(pid.as_str())
                    .or_default()
                    .push(idx);
            }
        }
        let local_threads: Vec<usize> = threads
            .iter()
            .enumerate()
            .filter(|(_, entry): &(usize, &ThreadSidebarRowMeta)| {
                let is_root: bool = match entry.try_get_parent_thread_id() {
                    Some(pid) => {
                        !known_ids.contains(pid.as_str()) || pid.as_str() == entry.get_id().as_str()
                    }
                    None => true,
                };
                is_root && !entry.get_execution_target().is_remote()
            })
            .map(|(idx, _): (usize, &ThreadSidebarRowMeta)| idx)
            .collect();
        let remote_threads: Vec<usize> = threads
            .iter()
            .enumerate()
            .filter(|(_, entry): &(usize, &ThreadSidebarRowMeta)| {
                let is_root: bool = match entry.try_get_parent_thread_id() {
                    Some(pid) => {
                        !known_ids.contains(pid.as_str()) || pid.as_str() == entry.get_id().as_str()
                    }
                    None => true,
                };
                is_root && entry.get_execution_target().is_remote()
            })
            .map(|(idx, _): (usize, &ThreadSidebarRowMeta)| idx)
            .collect();
        let show_split_headers: bool = !remote_threads.is_empty();
        let thread_groups: [(&str, Vec<usize>); 2] = [
            (t(list_loc, I18N_KEY_SIDEBAR_LOCAL_THREADS), local_threads),
            (t(list_loc, I18N_KEY_SIDEBAR_REMOTE_THREADS), remote_threads),
        ];
        let tree_ctx: ThreadTreeFlattenContext<'_> = ThreadTreeFlattenContext::new(
            &threads,
            &children_by_parent,
            &expanded_subtrees,
            &active_ancestors,
            &run_struct,
        );
        let mut rows: Vec<NodeId> = Vec::with_capacity(threads.len() + 2);
        let mut next_visuals: HashMap<String, HistoryRowVisuals> =
            HashMap::with_capacity(threads.len());
        let mut desc_memo: HashMap<&str, (usize, Option<ThreadRunStatus>)> =
            HashMap::with_capacity(threads.len());
        let row_radius: f32 = lg.get_radius_md();
        let active_press_default: Color = lp
            .interaction_colors(InteractionRole::NavItem, true, true, true)
            .get_bg();
        let inactive_press_default: Color = lp
            .interaction_colors(InteractionRole::NavItem, false, true, true)
            .get_bg();
        for (group_title, group_items) in thread_groups.into_iter() {
            if group_items.is_empty() {
                continue;
            }
            let mut flat_items: Vec<FlattenedThreadTreeRow> = Vec::with_capacity(group_items.len());
            let mut visited: HashSet<&str> = HashSet::with_capacity(group_items.len());
            let root_count: usize = group_items.len();
            for (r_idx, &root_idx) in group_items.iter().enumerate() {
                let is_last_root: bool = r_idx + 1 == root_count;
                flatten_thread_subtree(
                    root_idx,
                    (0, is_last_root),
                    &tree_ctx,
                    &[],
                    &mut visited,
                    &mut desc_memo,
                    &mut flat_items,
                );
            }
            if show_split_headers {
                let grp_header_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Space::Padding(Edges::new(4.0, SPACE_SM, 2.0, SPACE_SM))
                    Flex::Shrink(FlexFactor::None)
                };
                let grp_title_style: Style = style! {
                    Text::Size(Length::Number(10.5))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(lp.get_muted_foreground())
                };
                let grp_cnt_style: Style = style! {
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number(10.0))
                    Text::Color(lp.get_muted_foreground())
                };
                let grp_title_owned: String = group_title.to_string();
                let grp_cnt_owned: String = format!("{}", group_items.len());
                rows.push(view! {
                    row {
                        style: grp_header_style
                        text {
                            style: grp_title_style
                            { grp_title_owned }
                        }
                        text {
                            style: grp_cnt_style
                            { grp_cnt_owned }
                        }
                    }
                });
            }
            for (flat_idx, flat_row) in flat_items.into_iter().enumerate() {
                let Some(entry) = threads.get(flat_row.get_entry_index()) else {
                    continue;
                };
                let depth: usize = flat_row.get_depth();
                let descendant_count: usize = flat_row.get_descendant_count();
                let is_expanded: bool = flat_row.get_is_expanded();
                let is_last_sibling: bool = flat_row.get_is_last_sibling();
                let is_on_active_path: bool = flat_row.get_is_on_active_path();
                let collapsed_rollup: Option<ThreadRunStatus> =
                    flat_row.try_get_collapsed_rollup_status();
                let is_child_row: bool = depth > 0;
                let is_active: bool = entry.get_id().as_str() == active_id.as_str();
                let thread_id: String = entry.get_id().clone();
                let is_selected: bool =
                    is_multi_select && selected_ids.contains(thread_id.as_str());
                let struct_opt: Option<&(ThreadRunStatus, usize)> =
                    run_struct.get(thread_id.as_str());
                let status: ThreadRunStatus = struct_opt
                    .map(|(st, _): &(ThreadRunStatus, usize)| *st)
                    .unwrap_or_else(|| entry.get_last_run_status());
                let elapsed_secs: u64 = run_states_snap
                    .get(thread_id.as_str())
                    .map(|rt: &ThreadSidebarRuntime| rt.get_elapsed_secs())
                    .unwrap_or_else(|| entry.get_last_run_duration_secs());
                let pending_approvals: usize = struct_opt
                    .map(|(_, pending): &(ThreadRunStatus, usize)| *pending)
                    .unwrap_or(0);
                let active_hint: &str = run_states_snap
                    .get(thread_id.as_str())
                    .map(|rt: &ThreadSidebarRuntime| rt.get_active_tool_hint().as_str())
                    .unwrap_or("");
                let is_approval: bool = status == ThreadRunStatus::AwaitingApproval;
                let nav_active: bool = is_active && !is_multi_select;
                let nav_idle: SurfaceColors =
                    lp.interaction_colors(InteractionRole::NavItem, nav_active, false, false);
                let nav_hover: SurfaceColors =
                    lp.interaction_colors(InteractionRole::NavItem, nav_active, true, false);
                let nav_press: SurfaceColors =
                    lp.interaction_colors(InteractionRole::NavItem, nav_active, true, true);
                let (row_bg, row_border, hover_bg, press_bg, row_eff_bg, title_fg): (
                    Color,
                    Border,
                    Color,
                    Color,
                    Color,
                    Color,
                ) = if is_selected {
                    let pri_col: Color = lp.get_primary();
                    let fill: Color = ThemeTokens::blend_over(
                        pri_col.with_alpha(HIST_SELECTED_BG_ALPHA),
                        lp.get_card(),
                    );
                    let h_fill: Color = ThemeTokens::blend_over(
                        pri_col.with_alpha(HIST_SELECTED_HOVER_ALPHA),
                        lp.get_card(),
                    );
                    let p_fill: Color = ThemeTokens::blend_over(
                        pri_col.with_alpha(HIST_SELECTED_HOVER_ALPHA.saturating_add(16)),
                        lp.get_card(),
                    );
                    let border: Border = Border::new(HIST_SELECTED_BORDER_PX, pri_col);
                    let fg: Color = lp.readable_foreground_with(lp.get_foreground(), fill);
                    (fill, border, h_fill, p_fill, fill, fg)
                } else if is_approval && !is_multi_select {
                    let warn_col: Color = lp.get_warning();
                    let bg_alpha: u8 = if is_active {
                        HIST_APPROVAL_ACTIVE_BG_ALPHA
                    } else {
                        HIST_APPROVAL_BG_ALPHA
                    };
                    let fill: Color =
                        ThemeTokens::blend_over(warn_col.with_alpha(bg_alpha), lp.get_card());
                    let h_fill: Color = ThemeTokens::blend_over(
                        warn_col.with_alpha(HIST_APPROVAL_HOVER_ALPHA),
                        lp.get_card(),
                    );
                    let p_fill: Color = ThemeTokens::blend_over(
                        warn_col.with_alpha(HIST_APPROVAL_HOVER_ALPHA.saturating_add(16)),
                        lp.get_card(),
                    );
                    let border: Border = Border::new(HIST_APPROVAL_BORDER_PX, warn_col);
                    let fg: Color = lp.readable_foreground_with(lp.get_foreground(), fill);
                    (fill, border, h_fill, p_fill, fill, fg)
                } else {
                    let fill: Color = nav_idle.get_bg();
                    let eff: Color = if fill.get_alpha() == 0 {
                        lp.get_card()
                    } else {
                        ThemeTokens::blend_over(fill, lp.get_card())
                    };
                    let fg: Color = lp.readable_foreground_with(nav_idle.get_fg(), eff);
                    (
                        fill,
                        Border::new(0.0, COLOR_TRANSPARENT),
                        nav_hover.get_bg(),
                        nav_press.get_bg(),
                        eff,
                        fg,
                    )
                };
                let meta_fg: Color = if is_approval || is_selected {
                    lp.readable_foreground_with(lp.get_foreground(), row_eff_bg)
                } else {
                    lp.get_muted_foreground()
                };
                let (badge_opt, running_timer_node_opt, meta_line, a11y_suffix): (
                    Option<NodeId>,
                    Option<NodeId>,
                    String,
                    String,
                ) = build_thread_status_decoration(
                    entry.get_message_count(),
                    entry.get_updated_at().as_str(),
                    status,
                    elapsed_secs,
                    pending_approvals,
                    active_hint,
                    (list_loc, row_eff_bg, lp, is_child_row),
                );
                let st_sel: AgentClientState = st_list.clone();
                let consumed_click: Rc<Cell<bool>> = Rc::clone(&consumed_list);
                let thread_id_click: String = thread_id.clone();
                let on_select = move |_: &Event| {
                    if consumed_click.replace(false) {
                        return;
                    }
                    if st_sel.get_history_multi_select().get_untracked() {
                        st_sel.toggle_history_thread_selection(&thread_id_click);
                    } else {
                        st_sel.select_thread(&thread_id_click);
                    }
                };
                let emphasized_title: bool = is_active || is_approval;
                let title_weight: FontWeight = if emphasized_title || is_selected {
                    FontWeight::Medium
                } else {
                    FontWeight::Normal
                };
                let title_font_px: f32 = if is_child_row {
                    HIST_CHILD_ROW_FONT_PX
                } else {
                    HIST_ROOT_ROW_FONT_PX
                };
                let row_title_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Text::Size(Length::Number(title_font_px))
                    Text::Weight(title_weight)
                    Text::Color(title_fg)
                    Layout::Overflow(Overflow::Hidden)
                    Text::Overflow(TextOverflow::Ellipsis)
                    Interact::PointerEvents(PointerEvents::None)
                };
                let title_row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Space::Gap(Length::Number(6.0))
                    Interact::PointerEvents(PointerEvents::None)
                };
                let row_meta_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(11.0))
                    Text::Color(meta_fg)
                    Layout::Overflow(Overflow::Hidden)
                    Text::Overflow(TextOverflow::Ellipsis)
                    Interact::PointerEvents(PointerEvents::None)
                };
                let pill_pad: Edges = if is_child_row {
                    Edges::new(5.0, SPACE_SM, 5.0, SPACE_SM)
                } else {
                    Edges::new(6.0, SPACE_SM, 6.0, 4.0)
                };
                let pill_radius: f32 = if is_child_row {
                    lg.get_radius_sm()
                } else {
                    row_radius
                };
                let item_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(6.0))
                    Space::Padding(pill_pad)
                    Paint::Radius(Length::Number(pill_radius))
                    Paint::Background(row_bg)
                    Paint::Border(Border::new(row_border.get_width(), row_border.get_color()))
                    Layout::Overflow(Overflow::Hidden)
                    Flex::Shrink(FlexFactor::None)
                    Interact::Cursor(CursorIcon::Pointer)
                };
                let content_col_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Flex::Direction(FlexDirection::Column)
                    Space::Gap(Length::Number(2.0))
                    Layout::Overflow(Overflow::Hidden)
                    Interact::PointerEvents(PointerEvents::None)
                };
                let base_title: String =
                    I18nLabels::default_thread_title(list_loc, entry.get_title());
                let title_text: String = format_sidebar_thread_title(
                    depth,
                    &base_title,
                    entry.try_get_subagent_name().as_deref(),
                );
                let remote_pc_name_opt: Option<&str> = entry.get_execution_target().pc_name_ref();
                let pc_prefix: &str = t(list_loc, I18N_KEY_COMMON_PC_PREFIX);
                let remote_a11y: String = remote_pc_name_opt
                    .map(|pc_name: &str| format!(" · {pc_prefix} · {pc_name}"))
                    .unwrap_or_default();
                let item_a11y_base: String = format!("{title_text}{remote_a11y}");
                let item_a11y: String = format!("{item_a11y_base}{a11y_suffix}");
                let mut title_row_node: NodeId = NodeId::default();
                let mut title_text_node: NodeId = NodeId::default();
                let mut meta_text_node: NodeId = NodeId::default();
                let content_col: NodeId = if let Some(pc_name) = remote_pc_name_opt {
                    let remote_badge: NodeId =
                        build_remote_pc_thread_badge(pc_name, row_eff_bg, lp, list_loc);
                    let row_meta_flex_style: Style = style! {
                        Flex::Grow(FlexFactor::One)
                        Flex::Shrink(FlexFactor::One)
                        Width::Min(Length::Number(0.0))
                        Text::Size(Length::Number(11.0))
                        Text::Color(meta_fg)
                        Layout::Overflow(Overflow::Hidden)
                        Text::Overflow(TextOverflow::Ellipsis)
                        Interact::PointerEvents(PointerEvents::None)
                    };
                    let meta_row_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::Direction(FlexDirection::Row)
                        Flex::AlignItems(AlignItems::Center)
                        Space::Gap(Length::Number(5.0))
                        Interact::PointerEvents(PointerEvents::None)
                    };
                    view! {
                        column {
                            style: content_col_style
                            row {
                                node_ref: title_row_node
                                style: title_row_style
                                text {
                                    node_ref: title_text_node
                                    style: row_title_style
                                    { title_text }
                                }
                            }
                            row {
                                style: meta_row_style
                                { remote_badge }
                                text {
                                    node_ref: meta_text_node
                                    style: row_meta_flex_style
                                    { meta_line }
                                }
                            }
                        }
                    }
                } else {
                    view! {
                        column {
                            style: content_col_style
                            row {
                                node_ref: title_row_node
                                style: title_row_style
                                text {
                                    node_ref: title_text_node
                                    style: row_title_style
                                    { title_text }
                                }
                            }
                            text {
                                node_ref: meta_text_node
                                style: row_meta_style
                                { meta_line }
                            }
                        }
                    }
                };
                if !is_multi_select && let Some(badge_node) = badge_opt {
                    let ctx_b: Context = Context::current();
                    ctx_b.get_scene().with_write(
                        |tree: &mut SceneTree| {
                            tree.append_child(title_row_node, badge_node);
                        },
                        (),
                    );
                }
                let toggle_pill_opt: Option<NodeId> = if descendant_count > 0 && !is_multi_select {
                    Some(build_subtree_toggle_pill(
                        thread_id.clone(),
                        (is_expanded, descendant_count, collapsed_rollup),
                        row_eff_bg,
                        list_loc,
                        live_tok,
                        st_list.clone(),
                    ))
                } else {
                    None
                };
                let item_node: NodeId = view! {
                    row {
                        style: item_style
                        role: A11yRole::Button
                        a11y_label: item_a11y
                        on_click: on_select
                    }
                };
                let mut item_children: Vec<NodeId> = Vec::with_capacity(4);
                if is_multi_select {
                    item_children.push(build_history_checkbox(is_selected, lp, lg));
                } else if !is_child_row {
                    let active_bar_col: Color = if is_active {
                        nav_idle.get_border()
                    } else {
                        COLOR_TRANSPARENT
                    };
                    let active_bar_style: Style = style! {
                        Width::Size(Length::Number(HIST_ACTIVE_BAR_W_PX))
                        Height::Size(Length::Number(HIST_ACTIVE_BAR_H_PX))
                        Paint::Background(active_bar_col)
                        Paint::Radius(Length::Number(RADIUS_PILL))
                        Flex::Shrink(FlexFactor::None)
                        Interact::PointerEvents(PointerEvents::None)
                    };
                    item_children.push(view! {
                        view {
                            style: active_bar_style
                        }
                    });
                } else {
                    let child_dot_col: Color = match status {
                        ThreadRunStatus::Running => lp.get_primary(),
                        ThreadRunStatus::AwaitingApproval => lp.get_warning(),
                        ThreadRunStatus::Failed => lp.get_destructive(),
                        ThreadRunStatus::Completed => lp.get_success(),
                        ThreadRunStatus::Idle => lp.get_muted_foreground().with_alpha(140),
                    };
                    let child_dot_style: Style = style! {
                        Width::Size(Length::Number(HIST_SUBTREE_DOT_SIZE_PX))
                        Height::Size(Length::Number(HIST_SUBTREE_DOT_SIZE_PX))
                        Paint::Background(child_dot_col)
                        Paint::Radius(Length::Number(RADIUS_PILL))
                        Flex::Shrink(FlexFactor::None)
                        Interact::PointerEvents(PointerEvents::None)
                    };
                    item_children.push(view! {
                        view {
                            style: child_dot_style
                        }
                    });
                }
                item_children.push(content_col);
                if let Some(toggle_pill) = toggle_pill_opt {
                    item_children.push(toggle_pill);
                }
                Context::current().get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.append_children(item_node, &item_children);
                    },
                    (),
                );
                let final_row_node: NodeId = if is_child_row {
                    let gutter_w: f32 = SPACE_SM
                        + (depth.min(HIST_SUBTREE_MAX_INDENT_LEVELS) as f32)
                            * HIST_SUBTREE_INDENT_STEP_PX;
                    let gutter_style: Style = style! {
                        Width::Size(Length::Number(gutter_w))
                        Flex::Shrink(FlexFactor::None)
                        Interact::PointerEvents(PointerEvents::None)
                    };
                    let anc_rails_paint: Vec<(bool, bool)> = flat_row.get_ancestor_rails().clone();
                    let paint_rails = move |bounds: Rect, dl: &mut DisplayList| {
                        let cur_pal: ThemePalette =
                            UiThemeState::live_tokens_untracked(tokens).get_palette();
                        draw_sidebar_tree_rail_gutter(
                            depth,
                            is_last_sibling,
                            is_on_active_path,
                            &anc_rails_paint,
                            bounds,
                            dl,
                            cur_pal,
                        );
                    };
                    let pill_inset_style: Style = style! {
                        Flex::Grow(FlexFactor::One)
                        Flex::Shrink(FlexFactor::One)
                        Width::Min(Length::Number(0.0))
                        Flex::Direction(FlexDirection::Column)
                        Space::Padding(Edges::new(1.5, 0.0, 1.5, 0.0))
                    };
                    let tree_row_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::Direction(FlexDirection::Row)
                        Flex::AlignItems(AlignItems::Stretch)
                        Space::Gap(Length::Number(0.0))
                        Flex::Shrink(FlexFactor::None)
                    };
                    view! {
                        row {
                            style: tree_row_style
                            canvas {
                                style: gutter_style
                                painter: paint_rails
                            }
                            column {
                                style: pill_inset_style
                                { item_node }
                            }
                        }
                    }
                } else {
                    let root_top_pad: f32 = if flat_idx > 0 { 2.0 } else { 0.0 };
                    let root_wrap_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::Direction(FlexDirection::Column)
                        Space::Padding(Edges::new(root_top_pad, 0.0, 0.0, 0.0))
                        Flex::Shrink(FlexFactor::None)
                    };
                    view! {
                        column {
                            style: root_wrap_style
                            { item_node }
                        }
                    }
                };
                if matches!(
                    status,
                    ThreadRunStatus::Running | ThreadRunStatus::AwaitingApproval
                ) {
                    let msg_count_tick: usize = entry.get_message_count();
                    let updated_at_tick: String = entry.get_updated_at().clone();
                    let tid_tick: String = thread_id.clone();
                    let a11y_base_tick: String = item_a11y_base;
                    let last_seen: RefCell<(u64, String)> =
                        RefCell::new((elapsed_secs, active_hint.to_string()));
                    let ctx_tick: Context = Context::current();
                    let sc_weak: WeakSceneHandle = ctx_tick.get_scene().downgrade();
                    let run_tick_scope = move |_: Scope| -> Effect {
                        let tick_eff = move || {
                            let next_pair_opt: Option<(u64, String)> = run_states_sig
                                .with(|map: &BTreeMap<String, ThreadSidebarRuntime>| {
                                    map.get(tid_tick.as_str()).map(|rt: &ThreadSidebarRuntime| {
                                        (rt.get_elapsed_secs(), rt.get_active_tool_hint().clone())
                                    })
                                })
                                .flatten();
                            let Some((next_secs, next_hint)) = next_pair_opt else {
                                return;
                            };
                            if let Ok(mut prev_slot) = last_seen.try_borrow_mut() {
                                if prev_slot.0 == next_secs && prev_slot.1 == next_hint {
                                    return;
                                }
                                *prev_slot = (next_secs, next_hint.clone());
                            }
                            let (next_meta, next_a11y_suffix): (String, String) =
                                format_thread_status_text(
                                    msg_count_tick,
                                    updated_at_tick.as_str(),
                                    status,
                                    next_secs,
                                    &next_hint,
                                    locale_list_sig.get_untracked(),
                                );
                            let next_timer_text: Option<String> =
                                if running_timer_node_opt.is_some() {
                                    Some(format_elapsed_compact(next_secs))
                                } else {
                                    None
                                };
                            let next_item_a11y: String =
                                format!("{a11y_base_tick}{next_a11y_suffix}");
                            if let Some(sc_live) = sc_weak.upgrade() {
                                let write_meta = move |tree: &mut SceneTree| {
                                    if let Some(mnode) = tree.get_node_mut(meta_text_node) {
                                        let _: &mut SceneNode =
                                            mnode.set_kind(NodeKind::Text(next_meta));
                                        tree.mark_dirty(meta_text_node, DIRTY_TEXT | DIRTY_PAINT);
                                    }
                                    if let (Some(tnid), Some(t_txt)) =
                                        (running_timer_node_opt, next_timer_text)
                                        && let Some(tnode) = tree.get_node_mut(tnid)
                                    {
                                        let _: &mut SceneNode =
                                            tnode.set_kind(NodeKind::Text(t_txt));
                                        tree.mark_dirty(tnid, DIRTY_TEXT | DIRTY_PAINT);
                                    }
                                    if let Some(inode) = tree.get_node_mut(item_node)
                                        && let Some(mut props) = inode.a11y_props_ref().cloned()
                                    {
                                        let _: &mut A11yProps = props.set_label(next_item_a11y);
                                        let _: &mut SceneNode = inode.set_a11y(Some(props));
                                    }
                                };
                                sc_live.with_write(write_meta, ());
                            }
                        };
                        Effect::new(tick_eff)
                    };
                    let (tick_scope, _): (Scope, Effect) = Scope::run(run_tick_scope);
                    let attach_tick = move |tree: &mut SceneTree| {
                        tree.attach_scope(final_row_node, tick_scope);
                    };
                    ctx_tick.get_scene().with_write(attach_tick, ());
                }
                let (active_idle_bg, inactive_idle_bg): (Color, Color) = if is_selected {
                    (row_bg, row_bg)
                } else if is_approval && !is_multi_select {
                    let warn_col: Color = lp.get_warning();
                    (
                        ThemeTokens::blend_over(
                            warn_col.with_alpha(HIST_APPROVAL_ACTIVE_BG_ALPHA),
                            lp.get_card(),
                        ),
                        ThemeTokens::blend_over(
                            warn_col.with_alpha(HIST_APPROVAL_BG_ALPHA),
                            lp.get_card(),
                        ),
                    )
                } else if !is_multi_select {
                    (lp.get_accent(), COLOR_TRANSPARENT)
                } else {
                    (COLOR_TRANSPARENT, COLOR_TRANSPARENT)
                };
                let idle_bg_cell: Rc<Cell<Color>> = Rc::new(Cell::new(row_bg));
                let press_bg_cell: Rc<Cell<Color>> = Rc::new(Cell::new(press_bg));
                attach_history_thread_row_interaction(
                    item_node,
                    &st_list,
                    thread_id.clone(),
                    (
                        Rc::clone(&idle_bg_cell),
                        hover_bg,
                        Rc::clone(&press_bg_cell),
                        row_border,
                        pill_radius,
                    ),
                    (
                        Rc::clone(&consumed_list),
                        Rc::clone(&timer_list),
                        Rc::clone(&gen_list),
                        Rc::clone(&thread_list),
                    ),
                );
                let _: Option<HistoryRowVisuals> = next_visuals.insert(
                    thread_id.clone(),
                    HistoryRowVisuals {
                        item_node,
                        title_text_node,
                        idle_bg_cell,
                        press_bg_cell,
                        active_idle_bg,
                        inactive_idle_bg,
                        active_press_bg: active_press_default,
                        inactive_press_bg: inactive_press_default,
                        is_approval,
                        is_selected,
                    },
                );
                let tid_ctx_menu: String = thread_id;
                let st_row_key: AgentClientState = st_list.clone();
                let mut ctx_row_menu: Context = Context::current();
                ctx_row_menu.on_context_menu(item_node, move |ev: &Event| {
                    if let EventKind::ContextMenu(pt) = ev.get_kind() {
                        let _: bool = ctx_menu_rendered_tid.set(Some(tid_ctx_menu.clone()));
                        let _: bool = ctx_menu_sig.set(Some((tid_ctx_menu.clone(), *pt)));
                    }
                });
                ctx_row_menu.on_key(item_node, move |ev: &Event| {
                    if let EventKind::KeyDown(KeyCode::Delete | KeyCode::Backspace, _) =
                        ev.get_kind()
                        && st_row_key.get_history_multi_select().get_untracked()
                    {
                        let _: usize = st_row_key.delete_selected_history_threads();
                    }
                });
                rows.push(final_row_node);
            }
        }
        if let Ok(mut map) = mounted_row_visuals_build.try_borrow_mut() {
            *map = next_visuals;
        }
        mark_history_nodes_theme_owned(&rows);
        rows
    };
    let list_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Space::Gap(Length::Number(0.0))
        Space::Padding(Edges::new(2.0, 6.0, SPACE_SM, 6.0))
        Flex::Shrink(FlexFactor::None)
    };
    let thread_list_col: NodeId = view! {
        column {
            style: list_col_style
            bind_children: build_thread_rows
        }
    };
    let ctx_active_row: Context = Context::current();
    let scene_active_row: SceneHandle = ctx_active_row.get_scene().clone();
    let visuals_eff: Rc<RefCell<HashMap<String, HistoryRowVisuals>>> =
        Rc::clone(&mounted_row_visuals);
    let prev_tid_eff: Rc<RefCell<String>> = Rc::clone(&prev_active_tid);
    let (active_row_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_tid: String = active_id_sig.get();
            let old_tid: String = prev_tid_eff
                .try_borrow_mut()
                .map(|mut slot: RefMut<'_, String>| {
                    let prev: String = slot.clone();
                    *slot = next_tid.clone();
                    prev
                })
                .unwrap_or_default();
            if old_tid == next_tid {
                return;
            }
            let Ok(map) = visuals_eff.try_borrow() else {
                return;
            };
            let restyle: fn(&mut SceneTree, &HistoryRowVisuals, bool) =
                |tree: &mut SceneTree, vis: &HistoryRowVisuals, make_active: bool| {
                    let next_idle: Color = if make_active {
                        vis.active_idle_bg
                    } else {
                        vis.inactive_idle_bg
                    };
                    let next_press: Color = if make_active {
                        vis.active_press_bg
                    } else {
                        vis.inactive_press_bg
                    };
                    vis.idle_bg_cell.set(next_idle);
                    vis.press_bg_cell.set(next_press);
                    if let Some(node) = tree.get_node_mut(vis.item_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_idle));
                        tree.mark_dirty(vis.item_node, DIRTY_PAINT);
                    }
                    let next_weight: FontWeight =
                        if (make_active || vis.is_approval) || vis.is_selected {
                            FontWeight::Medium
                        } else {
                            FontWeight::Normal
                        };
                    if let Some(tnode) = tree.get_node_mut(vis.title_text_node) {
                        let _: &mut TextStyle =
                            tnode.get_mut_style().get_mut_text().set_weight(next_weight);
                        tree.mark_dirty(vis.title_text_node, DIRTY_TEXT | DIRTY_PAINT);
                    }
                };
            scene_active_row.with_write(
                |tree: &mut SceneTree| {
                    if let Some(old_vis) = map.get(old_tid.as_str()) {
                        restyle(tree, old_vis, false);
                    }
                    if let Some(new_vis) = map.get(next_tid.as_str()) {
                        restyle(tree, new_vis, true);
                    }
                },
                (),
            );
        })
    });
    ctx_active_row.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(thread_list_col, active_row_scope);
        },
        (),
    );
    let footer_divider: NodeId = view! {
        EuvDivider {
            tokens: init_tok
        }
    };
    let st_footer: AgentClientState = state.clone();
    let footer_loc_sig: Signal<AppLocale> = state.get_active_locale();
    let build_footer_buttons = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_loc: AppLocale = footer_loc_sig.get();
        let st_settings: AgentClientState = st_footer.clone();
        let on_settings = move |_: &Event| {
            st_settings.exit_history_multi_select();
            st_settings.close_overlay(OverlayLayer::TabletHistoryDrawer);
            st_settings.open_settings_tab(0);
        };
        let settings_btn: NodeId = mount_sidebar_footer_btn(
            AppIconGlyph::Gear,
            t(cur_loc, I18N_KEY_NAV_SETTINGS),
            t(cur_loc, I18N_KEY_NAV_SETTINGS),
            false,
            live_tok,
            on_settings,
        );
        let footer_nodes: Vec<NodeId> = vec![settings_btn];
        mark_history_nodes_theme_owned(&footer_nodes);
        footer_nodes
    };
    let footer_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM))
        Flex::Shrink(FlexFactor::None)
    };
    let utility_footer: NodeId = view! {
        row {
            style: footer_row_style
            bind_children: build_footer_buttons
        }
    };
    let ctx: Context = Context::current();
    let safe_hist_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_hist_bottom: f32 = safe_hist_sig.get_untracked().get_bottom().max(0.0);
    let middle_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    let mid_divider_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let threads_section_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    let pane_inner_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::new(0.0, hist_right_gutter, 0.0, 0.0))
        Flex::Shrink(FlexFactor::None)
    };
    let pane_scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Scroll)
    };
    let footer_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::new(0.0, 0.0, init_hist_bottom, 0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
        Paint::Background(pal.get_card())
    };
    let pane_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
        Paint::Background(pal.get_card())
    };
    let ctx_menu_portal: NodeId = {
        let mut ctx_m: Context = Context::current();
        let locale_ctx_sig: Signal<AppLocale> = state.get_active_locale();
        let st_ctx_items: AgentClientState = state.clone();
        let build_ctx_menu_items = move || -> Vec<NodeId> {
            let Some(target_tid) = ctx_menu_rendered_tid.get() else {
                return Vec::new();
            };
            let loc: AppLocale = locale_ctx_sig.get();
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let st_ctx_threads: Vec<AgentConversationThread> =
                st_ctx_items.get_threads().get_untracked();
            let has_children: bool = st_ctx_threads.iter().any(|t: &AgentConversationThread| {
                t.try_get_parent_thread_id().as_deref() == Some(target_tid.as_str())
            });
            let parent_tid_opt: Option<String> = st_ctx_threads
                .iter()
                .find(|t: &&AgentConversationThread| t.get_id().as_str() == target_tid.as_str())
                .and_then(|t: &AgentConversationThread| t.try_get_parent_thread_id().clone())
                .filter(|pid: &String| {
                    pid.as_str() != target_tid.as_str()
                        && st_ctx_threads
                            .iter()
                            .any(|t: &AgentConversationThread| t.get_id().as_str() == pid.as_str())
                });
            let mut built: Vec<NodeId> = Vec::with_capacity(6);
            if has_children {
                let is_exp: bool = st_ctx_items
                    .get_expanded_thread_subtrees()
                    .get_untracked()
                    .contains(target_tid.as_str());
                let st_sub: AgentClientState = st_ctx_items.clone();
                let tid_sub: String = target_tid.clone();
                let sub_lbl: &str = if is_exp {
                    t(loc, I18N_KEY_HISTORY_CTX_COLLAPSE_SUBSESSIONS)
                } else {
                    t(loc, I18N_KEY_HISTORY_CTX_EXPAND_SUBSESSIONS)
                };
                let sub_icon: &'static str = if is_exp {
                    ICON_KEY_CHEVRON_DOWN
                } else {
                    ICON_KEY_CHEVRON_RIGHT
                };
                built.push(mount_history_context_menu_row(
                    sub_icon,
                    sub_lbl.to_string(),
                    false,
                    lp,
                    lg,
                    move |_: &Event| {
                        let _: bool = ctx_menu_sig.set(None);
                        st_sub.toggle_thread_subtree_expanded(&tid_sub);
                    },
                ));
            }
            if let Some(parent_tid) = parent_tid_opt {
                let st_parent: AgentClientState = st_ctx_items.clone();
                built.push(mount_history_context_menu_row(
                    ICON_KEY_SIDEBAR,
                    t(loc, I18N_KEY_HISTORY_CTX_GO_TO_PARENT).to_string(),
                    false,
                    lp,
                    lg,
                    move |_: &Event| {
                        let _: bool = ctx_menu_sig.set(None);
                        st_parent.select_thread(&parent_tid);
                    },
                ));
            }
            let st_ms: AgentClientState = st_ctx_items.clone();
            let tid_ms: String = target_tid.clone();
            let select_row: NodeId = mount_history_context_menu_row(
                ICON_KEY_CHECK,
                t(loc, I18N_KEY_HISTORY_CTX_SELECT).to_string(),
                false,
                lp,
                lg,
                move |_: &Event| {
                    let _: bool = ctx_menu_sig.set(None);
                    st_ms.enter_history_multi_select(&tid_ms);
                },
            );
            let st_exp: AgentClientState = st_ctx_items.clone();
            let tid_exp: String = target_tid.clone();
            let export_row: NodeId = mount_history_context_menu_row(
                ICON_KEY_EXPORT,
                t(loc, I18N_KEY_HISTORY_CTX_EXPORT).to_string(),
                false,
                lp,
                lg,
                move |_: &Event| {
                    let _: bool = ctx_menu_sig.set(None);
                    st_exp.select_thread(&tid_exp);
                    st_exp.close_overlay(OverlayLayer::TabletHistoryDrawer);
                    st_exp.push_overlay(OverlayLayer::ExportModal);
                },
            );
            let div_node: NodeId = view! {
                EuvDivider {
                    tokens: live_tok
                }
            };
            let st_del: AgentClientState = st_ctx_items.clone();
            let tid_del: String = target_tid;
            let delete_row: NodeId = mount_history_context_menu_row(
                ICON_KEY_TRASH,
                t(loc, I18N_KEY_HISTORY_CTX_DELETE).to_string(),
                true,
                lp,
                lg,
                move |_: &Event| {
                    let _: bool = ctx_menu_sig.set(None);
                    let _: usize = st_del.delete_threads_batch(slice::from_ref(&tid_del));
                },
            );
            built.push(select_row);
            built.push(export_row);
            built.push(div_node);
            built.push(delete_row);
            mark_history_nodes_theme_owned(&built);
            built
        };
        let init_geo_ctx: ThemeGeometry = init_tok.get_geometry();
        let card_style: Style = style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(0.0), None, None, Some(0.0)))
            Width::Size(Length::Number(HIST_CONTEXT_MENU_WIDTH_PX))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(2.0))
            Space::Padding(Edges::all(4.0))
            Paint::Background(pal.get_card())
            Paint::Border(Border::new(init_geo_ctx.get_border_width(), pal.get_border()))
            Paint::Radius(Length::Number(init_geo_ctx.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
        };
        let portal_style: Style = style! {
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL + HIST_CONTEXT_MENU_Z_OFFSET))
            Layout::Display(Display::None)
            Interact::PointerEvents(PointerEvents::None)
            Interact::StopScroll(Toggle::On)
        };
        let mut menu_card: NodeId = NodeId::default();
        let menu_backdrop: NodeId = view! {
            portal {
                style: portal_style
                column {
                    node_ref: menu_card
                    style: card_style
                    role: A11yRole::Group
                    a11y_label: t(hist_loc, I18N_KEY_HISTORY_A11Y_CONTEXT_MENU).to_string()
                    bind_children: build_ctx_menu_items
                }
            }
        };
        ctx_m.on_pointer_down(menu_backdrop, move |ev: &Event| {
            if ev.get_target() == menu_backdrop {
                let _: bool = ctx_menu_sig.set(None);
            }
        });
        ctx_m.on_context_menu(menu_backdrop, move |ev: &Event| {
            if ev.get_target() == menu_backdrop {
                let _: bool = ctx_menu_sig.set(None);
            }
        });
        ctx_m.on_key(menu_card, move |ev: &Event| {
            if matches!(
                ev.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && ctx_menu_sig.get_untracked().is_some()
            {
                let _: bool = ctx_menu_sig.set(None);
            }
        });
        let h_cm_open: SceneHandle = ctx_m.get_scene().clone();
        let h_cm_theme: SceneHandle = ctx_m.get_scene().clone();
        let prev_cm_open: Cell<bool> = Cell::new(false);
        let st_cm_vis: AgentClientState = state.clone();
        let (cm_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let menu_opt: Option<(String, Point)> = ctx_menu_sig.get();
                let is_open: bool = menu_opt.is_some();
                let was_open: bool = prev_cm_open.replace(is_open);
                let reduced: bool = is_app_reduced_motion(&st_cm_vis);
                if let Some((_, click_pt)) = menu_opt {
                    let vp: Size = vp_size_sig.get_untracked();
                    let safe: SafeAreaInsets = safe_hist_sig.get_untracked();
                    let min_x: f32 = safe.get_left().max(0.0) + SPACE_XS;
                    let max_x: f32 = (vp.get_width()
                        - safe.get_right().max(0.0)
                        - HIST_CONTEXT_MENU_WIDTH_PX
                        - SPACE_XS)
                        .max(min_x);
                    let min_y: f32 = safe.get_top().max(0.0) + SPACE_XS;
                    let max_y: f32 = (vp.get_height()
                        - safe.get_bottom().max(0.0)
                        - HIST_CONTEXT_MENU_EST_HEIGHT_PX
                        - SPACE_XS)
                        .max(min_y);
                    let left_px: f32 = AgentSafeSync::clamp_f32(click_pt.get_x(), min_x, max_x);
                    let top_px: f32 = AgentSafeSync::clamp_f32(click_pt.get_y(), min_y, max_y);
                    h_cm_open.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(menu_card) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_left(Some(left_px))
                                    .set_top(Some(top_px));
                                tree.mark_dirty(menu_card, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                            animate_popover_enter(tree, menu_backdrop, menu_card, reduced);
                        },
                        (),
                    );
                } else if was_open {
                    h_cm_open.with_write(
                        |tree: &mut SceneTree| {
                            animate_popover_exit(tree, menu_backdrop, menu_card, reduced);
                        },
                        (),
                    );
                }
            });
            let h_cm_loc: SceneHandle = ctx_m.get_scene().clone();
            let _: Effect = Effect::new(move || {
                let cm_loc: AppLocale = locale_ctx_sig.get();
                let next_lbl: String = t(cm_loc, I18N_KEY_HISTORY_A11Y_CONTEXT_MENU).to_string();
                h_cm_loc.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(a11y) = tree
                            .get_node_mut(menu_card)
                            .and_then(|node: &mut SceneNode| node.get_mut_a11y().as_mut())
                        {
                            let _: &mut A11yProps = a11y.set_label(next_lbl);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let lp: ThemePalette = live_tok.get_palette();
                let lg: ThemeGeometry = live_tok.get_geometry();
                h_cm_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(menu_card) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(lp.get_card()))
                                .set_border(Border::new(lg.get_border_width(), lp.get_border()))
                                .set_radius(CornerRadius::all(lg.get_radius_lg()));
                            tree.mark_dirty(menu_card, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx_m.get_scene().with_write(
            |tree: &mut SceneTree| {
                UiThemeState::mark_owned(tree, &[menu_card]);
                tree.attach_scope(menu_backdrop, cm_scope);
            },
            (),
        );
        menu_backdrop
    };
    let mut footer_host_node: NodeId = NodeId::default();
    let mut threads_scroll_node: NodeId = NodeId::default();
    let pane_node: NodeId = view! {
        column {
            style: pane_style
            role: A11yRole::Navigation
            a11y_label: t(hist_loc, I18N_KEY_SHELL_A11Y_SIDEBAR_NAV).to_string()
            { top_header }
            column {
                style: middle_col_style
                { nav_section }
                column {
                    style: mid_divider_wrap_style
                    { mid_divider }
                }
                column {
                    style: threads_section_style
                    { threads_heading_host }
                    { multi_select_bar_host }
                    scroll {
                        node_ref: threads_scroll_node
                        style: pane_scroll_style
                        a11y_label: t(hist_loc, I18N_KEY_HISTORY_A11Y_THREADS_SCROLL).to_string()
                        column {
                            style: pane_inner_style
                            { thread_list_col }
                        }
                    }
                }
            }
            column {
                node_ref: footer_host_node
                style: footer_host_style
                { footer_divider }
                { utility_footer }
            }
            { ctx_menu_portal }
        }
    };
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let handle_hist_safe: SceneHandle = ctx.get_scene().clone();
    let handle_hist_loc: SceneHandle = ctx.get_scene().clone();
    let locale_pane_sig: Signal<AppLocale> = state.get_active_locale();
    let gesture_sig: Signal<Option<GestureEvent>> = ctx.get_gesture();
    let st_gesture: AgentClientState = state.clone();
    let ctx_gesture: Context = ctx.clone();
    let (pane_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let live_loc: AppLocale = locale_pane_sig.get();
            let nav_lbl: String = t(live_loc, I18N_KEY_SHELL_A11Y_SIDEBAR_NAV).to_string();
            let new_lbl: String = t(live_loc, I18N_KEY_SIDEBAR_NEW_THREAD).to_string();
            let ws_scroll_lbl: String =
                t(live_loc, I18N_KEY_HISTORY_A11Y_WORKSPACE_SCROLL).to_string();
            let threads_scroll_lbl: String =
                t(live_loc, I18N_KEY_HISTORY_A11Y_THREADS_SCROLL).to_string();
            handle_hist_loc.with_write(
                |tree: &mut SceneTree| {
                    for (nid, lbl) in [
                        (pane_node, nav_lbl),
                        (new_btn, new_lbl),
                        (nav_scroll_node, ws_scroll_lbl),
                        (threads_scroll_node, threads_scroll_lbl),
                    ] {
                        if let Some(a11y) = tree
                            .get_node_mut(nid)
                            .and_then(|node: &mut SceneNode| node.get_mut_a11y().as_mut())
                        {
                            let _: &mut A11yProps = a11y.set_label(lbl);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let next_vp: WorkspaceViewportMode =
                AgentClientState::classify_viewport(vp_size_sig.get().get_width());
            let _: bool = vp_nav_sig.set_if_changed(next_vp);
        });
        let _: Effect = Effect::new(move || {
            let next_bottom: f32 = safe_hist_sig.get().get_bottom().max(0.0);
            let next_pad: Edges = Edges::new(0.0, 0.0, next_bottom, 0.0);
            handle_hist_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(footer_host_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            tree.mark_dirty(footer_host_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            if let Some(ev) = gesture_sig.get()
                && ev.get_kind() == GestureEventKind::LongPress
                && !st_gesture.get_history_multi_select().get_untracked()
            {
                let held_tid: Option<String> = hold_thread
                    .try_borrow_mut()
                    .ok()
                    .and_then(|mut slot: RefMut<'_, Option<String>>| slot.take());
                if let Some(tid_str) = held_tid {
                    let prev_tid: u64 = hold_timer_id.replace(0);
                    ctx_gesture.cancel_timeout(prev_tid);
                    hold_gen.set(hold_gen.get().wrapping_add(1));
                    long_press_consumed.set(true);
                    st_gesture.enter_history_multi_select(&tid_str);
                }
            }
        });
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let lp: ThemePalette = live_tok.get_palette();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    UiThemeState::mark_owned(
                        tree,
                        &[
                            pane_node,
                            footer_host_node,
                            sec_label_node,
                            mid_divider,
                            footer_divider,
                        ],
                    );
                    for &bg_id in [pane_node, footer_host_node].iter() {
                        if let Some(node) = tree.get_node_mut(bg_id) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(lp.get_card()));
                            tree.mark_dirty(bg_id, DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(sec_label_node) {
                        let _: &mut TextStyle = node
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(lp.get_muted_foreground());
                        tree.mark_dirty(sec_label_node, DIRTY_PAINT);
                    }
                    for &div_id in [mid_divider, footer_divider].iter() {
                        if let Some(node) = tree.get_node_mut(div_id) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(lp.get_border()));
                            tree.mark_dirty(div_id, DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(pane_node, pane_scope);
        },
        (),
    );
    pane_node
}
