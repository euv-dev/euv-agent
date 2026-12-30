use super::*;

/// Reads the current scene root layout width in logical pixels.
///
/// # Arguments
///
/// - `&SceneTree` - Active scene tree reference.
///
/// # Returns
///
/// - `f32` - Root viewport width in logical pixels (`0.0` before first layout pass).
#[must_use]
fn current_scene_root_width(tree: &SceneTree) -> f32 {
    tree.get_node(tree.get_root())
        .map(|node: &SceneNode| node.get_layout_box().get_bounds().get_width())
        .unwrap_or(0.0)
}

/// Computes symmetric `(left_gutter, right_gutter)` horizontal insets (`0.0, 0.0`) so chat message bubbles, code blocks, and action bars utilize the full available width without side indentation.
///
/// # Arguments
///
/// - `f32` - Active scene root width in logical pixels (retained for responsive signature stability).
/// - `bool` - `true` for right-aligned user messages, `false` for left-aligned assistant/system messages.
///
/// # Returns
///
/// - `(f32, f32)` - Zero horizontal `(left_gutter, right_gutter)` padding values in logical pixels.
#[must_use]
fn chat_message_horizontal_gutters(root_w: f32, is_user: bool) -> (f32, f32) {
    let _: (f32, bool) = (root_w, is_user);
    (CHAT_MSG_AVATAR_GUTTER_PX, CHAT_MSG_AVATAR_GUTTER_PX)
}

/// Enables interactive text selection and copy across a mounted chat message bubble and any embedded `EuvCodeBlock` code bodies while keeping headers, buttons, and line-number gutters non-selectable, reusing caller-owned scratch vectors to avoid per-node allocations.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree containing the mounted bubble.
/// - `NodeId` - Bubble container node handle.
/// - `&mut Vec<NodeId>` - Reusable DFS traversal stack buffer.
/// - `&mut Vec<NodeId>` - Reusable scratch buffer for horizontal code scroll children.
fn enable_selectable_text_in_bubble_subtree_with_scratch(
    tree: &mut SceneTree,
    root: NodeId,
    stack: &mut Vec<NodeId>,
    code_children: &mut Vec<NodeId>,
) {
    let root_needs_sel: bool = tree.get_node(root).is_some_and(|node: &SceneNode| {
        node.style_ref().text_ref().text_select_mode() != Some(TextSelectMode::SelectAndCopy)
    });
    if root_needs_sel && let Some(node) = tree.get_node_mut(root) {
        let _: &mut TextStyle = node
            .get_mut_style()
            .get_mut_text()
            .set_text_select(Some(TextSelectMode::SelectAndCopy));
    }
    stack.clear();
    stack.push(root);
    while let Some(cur) = stack.pop() {
        let (cur_skip_subtree, mark_cur_text, is_code_h_scroll, mark_cur_scroll): (
            bool,
            bool,
            bool,
            bool,
        ) = match tree.get_node(cur) {
            Some(node) => {
                let is_interactive_a11y: bool =
                    node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        matches!(
                            a.get_role(),
                            A11yRole::Button
                                | A11yRole::Switch
                                | A11yRole::Checkbox
                                | A11yRole::Link
                        )
                    });
                let skip: bool = cur != root
                    && (matches!(node.get_kind(), NodeKind::Portal)
                        || node.style_ref().get_layout().get_z_index() >= Z_INDEX_FULLSCREEN
                        || is_interactive_a11y
                        || node.style_ref().get_paint().get_cursor() == CursorIcon::Pointer);
                if skip {
                    (true, false, false, false)
                } else {
                    let sel_mode: Option<TextSelectMode> =
                        node.style_ref().text_ref().text_select_mode();
                    let need_txt: bool = matches!(node.get_kind(), NodeKind::Text(_))
                        && sel_mode != Some(TextSelectMode::None)
                        && sel_mode != Some(TextSelectMode::SelectAndCopy);
                    let code_scroll: bool = matches!(node.get_kind(), NodeKind::ScrollView)
                        && node.parent_id().is_some_and(|pid: NodeId| {
                            tree.get_node(pid).is_some_and(|pnode: &SceneNode| {
                                pnode.style_ref().get_layout().get_flex_direction()
                                    == FlexDirection::Row
                            })
                        });
                    let need_scroll: bool =
                        code_scroll && sel_mode != Some(TextSelectMode::SelectAndCopy);
                    (false, need_txt, code_scroll, need_scroll)
                }
            }
            None => (true, false, false, false),
        };
        if cur_skip_subtree {
            continue;
        }
        if (mark_cur_text || mark_cur_scroll)
            && let Some(node) = tree.get_node_mut(cur)
        {
            let _: &mut TextStyle = node
                .get_mut_style()
                .get_mut_text()
                .set_text_select(Some(TextSelectMode::SelectAndCopy));
        }
        if !is_code_h_scroll {
            stack.extend(tree.children_iter(cur));
            continue;
        }
        code_children.clear();
        code_children.extend(tree.children_iter(cur));
        let child_count: usize = code_children.len();
        for idx in 0..child_count {
            let child_id: NodeId = code_children[idx];
            let child_needs_sel: bool = tree.get_node(child_id).is_some_and(|cnode: &SceneNode| {
                cnode.style_ref().text_ref().text_select_mode()
                    != Some(TextSelectMode::SelectAndCopy)
            });
            if child_needs_sel && let Some(cnode) = tree.get_node_mut(child_id) {
                let _: &mut TextStyle = cnode
                    .get_mut_style()
                    .get_mut_text()
                    .set_text_select(Some(TextSelectMode::SelectAndCopy));
            }
            let gc_start: usize = code_children.len();
            code_children.extend(tree.children_iter(child_id));
            for gc_id in code_children.iter().skip(gc_start).copied() {
                let gc_needs_sel: bool = tree.get_node(gc_id).is_some_and(|gc_node: &SceneNode| {
                    let mode: Option<TextSelectMode> =
                        gc_node.style_ref().text_ref().text_select_mode();
                    mode != Some(TextSelectMode::SelectAndCopy)
                        && (mode == Some(TextSelectMode::None)
                            || matches!(gc_node.get_kind(), NodeKind::Text(_)))
                });
                if gc_needs_sel && let Some(gc_node) = tree.get_node_mut(gc_id) {
                    let _: &mut TextStyle = gc_node
                        .get_mut_style()
                        .get_mut_text()
                        .set_text_select(Some(TextSelectMode::SelectAndCopy));
                }
            }
            code_children.truncate(gc_start);
            stack.push(child_id);
        }
    }
}

/// Enables interactive text selection and copy across a mounted chat message bubble and any embedded `EuvCodeBlock` code bodies while keeping headers, buttons, and line-number gutters non-selectable.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree containing the mounted bubble.
/// - `NodeId` - Bubble container node handle.
fn enable_selectable_text_in_bubble_subtree(tree: &mut SceneTree, root: NodeId) {
    let mut stack: Vec<NodeId> = Vec::with_capacity(32);
    let mut code_children: Vec<NodeId> = Vec::new();
    enable_selectable_text_in_bubble_subtree_with_scratch(
        tree,
        root,
        &mut stack,
        &mut code_children,
    );
}

/// Attaches a scoped reactive effect to a live-streaming `EuvChatMessage` so newly materialized Markdown blocks and fenced `EuvCodeBlock` bodies inherit `TextSelectMode::SelectAndCopy` as chunks stream in.
///
/// # Arguments
///
/// - `NodeId` - Mounted `EuvChatMessage` root handle.
/// - `Signal<String>` - Live streaming Markdown content signal driving the message bubble.
fn attach_live_bubble_selection_sync(msg_root: NodeId, content_sig: Signal<String>) {
    let ctx: Context = Context::current();
    let h_scene: SceneHandle = ctx.get_scene().clone();
    let scratch_bufs: Rc<RefCell<(Vec<NodeId>, Vec<NodeId>)>> =
        Rc::new(RefCell::new((Vec::with_capacity(32), Vec::new())));
    let (sel_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let _: usize = content_sig
                .try_with_ref(|txt: &String| txt.len())
                .unwrap_or(0);
            h_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(host_id) = tree.children_iter(msg_root).nth(1) {
                        let bubble_id: NodeId =
                            tree.children_iter(host_id).next().unwrap_or(host_id);
                        if let Ok(mut guard) = scratch_bufs.try_borrow_mut() {
                            let (stack, code_children): &mut (Vec<NodeId>, Vec<NodeId>) =
                                &mut guard;
                            enable_selectable_text_in_bubble_subtree_with_scratch(
                                tree,
                                bubble_id,
                                stack,
                                code_children,
                            );
                        } else {
                            enable_selectable_text_in_bubble_subtree(tree, bubble_id);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(msg_root, sel_scope);
        },
        (),
    );
}

/// Wraps the bubble child of a mounted `EuvChatMessage` inside a full-width alignment container with zero side indentation so both left (assistant/system) and right (user) bubbles maximize horizontal width.
///
/// # Arguments
///
/// - `NodeId` - Root node returned by `EuvChatMessage::mount`.
/// - `ChatRole` - Message role controlling left vs. right alignment.
fn align_chat_message_bubble_with_author(msg_root: NodeId, role: ChatRole) {
    let is_user: bool = role == ChatRole::User;
    let ctx: Context = Context::current();
    let (root_w, bubble_opt): (f32, Option<NodeId>) = ctx.get_scene().with_read(
        |tree: &SceneTree| -> (f32, Option<NodeId>) {
            (
                current_scene_root_width(tree),
                tree.children_iter(msg_root).nth(1),
            )
        },
        (0.0, None),
    );
    let Some(bubble_id) = bubble_opt else {
        return;
    };
    let is_ultra_narrow: bool = root_w > 0.0 && root_w < CHAT_MSG_ULTRA_NARROW_VIEWPORT_PX;
    let (left_gutter, right_gutter): (f32, f32) = chat_message_horizontal_gutters(root_w, is_user);
    let host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(if is_user { AlignItems::End } else { AlignItems::Start })
        Space::Padding(Edges::new(0.0, right_gutter, 0.0, left_gutter))
        Flex::Shrink(FlexFactor::None)
        Paint::Background(COLOR_TRANSPARENT)
    };
    let host_id: NodeId = view! {
        column {
            style: host_style
        }
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: bool = tree.replace_child(msg_root, bubble_id, host_id);
            tree.append_child(host_id, bubble_id);
            if let Some(node) = tree.get_node_mut(bubble_id) {
                let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                let _: &mut LayoutStyle = layout
                    .set_max_width(Length::Percent(100.0))
                    .set_min_width(Length::Number(0.0));
                if is_ultra_narrow {
                    let _: &mut LayoutStyle =
                        layout.set_padding(Edges::new(10.0, 10.0, 10.0, 10.0));
                }
            }
            enable_selectable_text_in_bubble_subtree(tree, bubble_id);
            tree.mark_dirty(msg_root, DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT);
        },
        (),
    );
}

/// Computes logical spacing tuples `(lane_pad, msg_gap, card_pad)` from [`UiDensity`] and viewport compactness.
///
/// # Arguments
///
/// - `UiDensity` - Active user density preference.
/// - `bool` - `true` on compact mobile viewports.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Logical `(lane_pad, msg_gap, card_pad)` pixel measurements.
fn chat_density_metrics(density: UiDensity, is_compact: bool) -> (f32, f32, f32) {
    match density {
        UiDensity::Compact => (if is_compact { 4.0 } else { 6.0 }, 6.0, 10.0),
        UiDensity::Comfortable => (if is_compact { 6.0 } else { 8.0 }, SPACE_SM, 14.0),
        UiDensity::Spacious => (if is_compact { 8.0 } else { 12.0 }, 14.0, 18.0),
    }
}

/// Resolves surface corner radius for welcome and quick-connect cards from [`CornerRadiusPreset`].
///
/// # Arguments
///
/// - `CornerRadiusPreset` - Active user corner radius preset.
/// - `ThemeGeometry` - Active theme geometry tokens.
///
/// # Returns
///
/// - `f32` - Resolved card corner radius in logical pixels.
fn chat_card_radius(preset: CornerRadiusPreset, geo: ThemeGeometry) -> f32 {
    match preset {
        CornerRadiusPreset::Sharp => 4.0,
        CornerRadiusPreset::Balanced => geo.get_radius_lg(),
        CornerRadiusPreset::Rounded => 14.0,
    }
}

/// Resolves the reading lane `MaxWidth` [`Length`] from [`ReadingLaneWidth`].
///
/// # Arguments
///
/// - `ReadingLaneWidth` - Active reading lane width preset.
///
/// # Returns
///
/// - `Length` - Target reading lane maximum width.
fn chat_reading_lane_max_width(width: ReadingLaneWidth) -> Length {
    match width.max_width_px() {
        Some(px) => Length::Number(px),
        None => Length::Percent(100.0),
    }
}

/// Filters the raw composer telemetry caption according to the user's [`TelemetryVisibility`] preferences, omitting the `ctx` segment now rendered by the circular context ring gauge.
///
/// # Arguments
///
/// - `&str` - Raw telemetry caption (`"{elapsed} · {tok} · ctx {pct}"`).
/// - `TelemetryVisibility` - Active telemetry visibility switches.
///
/// # Returns
///
/// - `String` - Filtered telemetry caption left of the Send button.
fn filter_composer_telemetry(raw: &str, tele: TelemetryVisibility) -> String {
    if raw.is_empty() {
        return String::new();
    }
    let show_elapsed: bool = tele.get_show_elapsed_time();
    let show_comp: bool = tele.get_show_composer_telemetry();
    if !show_elapsed && !show_comp {
        return String::new();
    }
    let mut out: String = String::new();
    for segment in raw.split(CHAT_TELE_SEP) {
        let trimmed: &str = segment.trim();
        if trimmed.is_empty() || trimmed.starts_with(CHAT_TELE_CTX_MARKER) {
            continue;
        }
        let is_token_seg: bool = trimmed.contains(CHAT_TELE_TOK_MARKER);
        let keep: bool = if is_token_seg {
            show_comp
        } else {
            show_elapsed
        };
        if keep {
            if out.is_empty() {
                out.reserve(raw.len());
            } else {
                out.push_str(CHAT_TELE_SEP);
            }
            out.push_str(trimmed);
        }
    }
    out
}

/// Mounts one compact monospace metric pill inside the Mission Charter inspector.
///
/// # Arguments
///
/// - `String` - Metric caption text.
/// - `Color` - Pill background color.
/// - `Color` - Readable pill foreground color.
///
/// # Returns
///
/// - `NodeId` - Mounted metric pill node handle.
#[must_use]
fn mount_chat_metric_chip(text_val: String, bg: Color, fg: Color) -> NodeId {
    let st: Style = style! {
        Width::Size(Length::FitContent)
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(10.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg)
        Paint::Background(bg)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Space::Padding(Edges::new(3.0, 8.0, 3.0, 8.0))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        text {
            style: st
            { text_val }
        }
    }
}

/// Attaches a hover [`PaintStyle`] to `node_id` in the active scene tree.
///
/// # Arguments
///
/// - `NodeId` - Target mounted scene node handle.
/// - `PaintStyle` - Hover paint with radius and border matching idle state.
fn attach_chat_hover_paint(node_id: NodeId, hover_paint: PaintStyle) {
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

/// Marks `root` and every descendant node inside `tree` as reactively theme-owned so root-level in-place remapping never overwrites freshly themed children.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active retained scene tree.
/// - `NodeId` - Subtree root node handle.
fn mark_chat_subtree_theme_owned(tree: &mut SceneTree, root: NodeId) {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        tree.set_theme_owned(nid, true);
        for child in tree.children_iter(nid) {
            stack.push(child);
        }
    }
}

/// Computes whether the chat timeline should stay auto-scrolled to the bottom after a scroll event.
///
/// # Arguments
///
/// - `bool` - Previous sticky-bottom follow state.
/// - `f32` - Current vertical scroll offset in logical pixels.
/// - `f32` - Maximum vertical scroll offset `(content_height - viewport_height).max(0.0)`.
/// - `f32` - Signed vertical scroll delta (negative = scrolling upward toward history).
///
/// # Returns
///
/// - `bool` - `true` when incoming messages should continue snapping to bottom; `false` when the user is reading history.
#[must_use]
pub(crate) fn update_chat_auto_scroll_stickiness(
    was_sticky: bool,
    scroll_y: f32,
    max_scroll_y: f32,
    event_dy: f32,
) -> bool {
    if max_scroll_y <= 1.0 {
        return true;
    }
    let distance_from_bottom: f32 = (max_scroll_y - scroll_y).max(0.0);
    if event_dy < -0.5 {
        return false;
    }
    if distance_from_bottom <= 48.0 && event_dy >= 0.0 {
        return true;
    }
    if was_sticky && event_dy >= 0.0 {
        return true;
    }
    false
}

/// Resolves whether the chat viewport should follow the bottom anchor, hold at the active turn's start, or remain paused because the user scrolled away.
///
/// # Arguments
///
/// - `bool` - Whether automatic bottom-follow is currently engaged.
/// - `f32` - Current vertical scroll offset in logical pixels.
/// - `f32` - Visible scroll viewport height in logical pixels.
/// - `f32` - Total scrollable content height in logical pixels.
/// - `Option<f32>` - Top Y offset of the active assistant turn in content coordinates, if available.
///
/// # Returns
///
/// - `SmartScrollAction` - Resolved reading-safe auto-scroll action.
#[must_use]
pub(crate) fn resolve_smart_chat_auto_scroll(
    stick_to_bottom: bool,
    _scroll_y: f32,
    viewport_h: f32,
    content_h: f32,
    active_turn_top_y: Option<f32>,
) -> SmartScrollAction {
    if !stick_to_bottom {
        return SmartScrollAction::UserScrolledAway;
    }
    if viewport_h <= 1.0 {
        return SmartScrollAction::FollowBottom;
    }
    if let Some(turn_top_y) = active_turn_top_y {
        let turn_h: f32 = (content_h - turn_top_y).max(0.0);
        let fit_limit: f32 = (viewport_h - CHAT_SMART_SCROLL_FIT_MARGIN_PX).max(1.0);
        if turn_h > fit_limit {
            return SmartScrollAction::HoldTurnStart;
        }
    }
    SmartScrollAction::FollowBottom
}

/// Evaluates whether the latest rendered chat message's bottom edge sits below the visible chat viewport (above the composer dock) by more than `threshold_px`.
///
/// # Arguments
///
/// - `Option<f32>` - Screen-space bottom Y coordinate of the latest visible chat message or streaming turn.
/// - `f32` - Screen-space bottom Y coordinate of the unobstructed chat viewport (top edge of `composer_dock` when visible, else scroll container bottom).
/// - `f32` - Minimum vertical overhang in logical pixels before the floating Jump to Latest pill appears.
///
/// # Returns
///
/// - `bool` - `true` strictly when the latest message is positioned below the visible viewport.
#[must_use]
pub(crate) fn is_latest_chat_message_below_viewport(
    latest_item_bottom_y: Option<f32>,
    visible_viewport_bottom_y: f32,
    threshold_px: f32,
) -> bool {
    let Some(latest_bottom) = latest_item_bottom_y else {
        return false;
    };
    if !latest_bottom.is_finite() || !visible_viewport_bottom_y.is_finite() {
        return false;
    }
    if visible_viewport_bottom_y <= 1.0 {
        return false;
    }
    let margin: f32 = if threshold_px.is_finite() {
        threshold_px.max(0.0)
    } else {
        0.0
    };
    latest_bottom > visible_viewport_bottom_y + margin
}

/// Resolves the Jump to Latest hysteresis threshold (`64px` to show, `28px` to hide) to prevent boundary flicker.
///
/// # Arguments
///
/// - `bool` - `true` when the Jump to Latest pill is currently visible.
///
/// # Returns
///
/// - `f32` - Hysteresis overhang threshold in logical pixels.
#[must_use]
pub(crate) fn resolve_chat_unread_threshold_px(currently_shown: bool) -> f32 {
    if currently_shown {
        CHAT_UNREAD_PILL_HIDE_THRESHOLD_PX
    } else {
        CHAT_UNREAD_PILL_SHOW_THRESHOLD_PX
    }
}

/// Returns whether the currently focused scene node is a `NodeKind::Input` nested inside `stream_scroll_node` (for example a dynamic UI input card inside the chat stream).
///
/// # Arguments
///
/// - `&SceneTree` - Active retained scene tree.
/// - `NodeId` - Chat stream scroll container handle.
///
/// # Returns
///
/// - `bool` - `true` when an editable input inside the chat stream currently owns focus.
#[must_use]
fn is_dynamic_stream_input_focused(tree: &SceneTree, stream_scroll_node: NodeId) -> bool {
    let Some(focused_id) = tree.get_focus().focused_node() else {
        return false;
    };
    let is_input: bool = tree
        .get_node(focused_id)
        .is_some_and(|node: &SceneNode| matches!(node.get_kind(), NodeKind::Input(_)));
    if !is_input {
        return false;
    }
    let mut cursor: Option<NodeId> = tree
        .get_node(focused_id)
        .and_then(|node: &SceneNode| node.parent_id());
    while let Some(nid) = cursor {
        if nid == stream_scroll_node {
            return true;
        }
        cursor = tree
            .get_node(nid)
            .and_then(|node: &SceneNode| node.parent_id());
    }
    false
}

/// Measures screen-space `(latest_item_bottom_y, visible_viewport_bottom_y)` for the active chat stream, excluding `bottom_safe_spacer` and keeping `visible_viewport_bottom_y` invariant across composer chrome auto-hide via `cached_dock_h`.
///
/// # Arguments
///
/// - `&SceneTree` - Active laid-out scene tree.
/// - `(NodeId, NodeId, NodeId, NodeId)` - Scene nodes `(stream_scroll_node, messages_host, streaming_host, composer_dock)`.
/// - `(f32, bool, f32)` - Stream metrics `(cached_dock_h, is_streaming_now, est_stream_h)`.
///
/// # Returns
///
/// - `Option<(Option<f32>, f32)>` - Measured `(latest_bottom_y, visible_viewport_bottom_y)` when the scroll viewport has valid laid-out height.
#[must_use]
fn measure_chat_latest_vs_viewport_bottom(
    tree: &SceneTree,
    nodes: (NodeId, NodeId, NodeId, NodeId),
    metrics: (f32, bool, f32),
) -> Option<(Option<f32>, f32)> {
    let (stream_scroll_node, messages_host, streaming_host, composer_dock): (
        NodeId,
        NodeId,
        NodeId,
        NodeId,
    ) = nodes;
    let (cached_dock_h, is_streaming_now, est_stream_h): (f32, bool, f32) = metrics;
    let scroll_rect: Rect = tree.node_screen_bounds(stream_scroll_node)?;
    if scroll_rect.get_height() <= 1.0 {
        return None;
    }
    let scroll_top: f32 = scroll_rect.get_y();
    let scroll_bottom: f32 = scroll_top + scroll_rect.get_height();
    let fallback_visible_bottom: f32 = if cached_dock_h.is_finite() && cached_dock_h > 1.0 {
        (scroll_bottom - cached_dock_h).max(scroll_top + 24.0)
    } else {
        scroll_bottom
    };
    let visible_bottom: f32 = tree
        .get_node(composer_dock)
        .filter(|n: &&SceneNode| n.style_ref().get_layout().get_display() != Display::None)
        .and_then(|_| tree.node_screen_bounds(composer_dock))
        .map(|dock_rect: Rect| {
            let dock_top: f32 = dock_rect.get_y();
            if dock_rect.get_height() > 1.0
                && dock_top > scroll_top + 24.0
                && dock_top < scroll_bottom
            {
                dock_top
            } else {
                fallback_visible_bottom
            }
        })
        .unwrap_or(fallback_visible_bottom);
    let mut latest_bottom: Option<f32> = None;
    if is_streaming_now {
        let stream_last: Option<f32> = tree
            .children_iter(streaming_host)
            .rev()
            .filter_map(|cid: NodeId| {
                let node: &SceneNode = tree.get_node(cid)?;
                if node.style_ref().get_layout().get_display() == Display::None {
                    return None;
                }
                let r: Rect = tree.node_screen_bounds(cid)?;
                if r.get_height() > 0.5 {
                    Some(r.get_y() + r.get_height())
                } else {
                    None
                }
            })
            .next();
        let stream_host_rect: Option<Rect> = tree.node_screen_bounds(streaming_host);
        let measured_stream: Option<f32> = stream_last.or_else(|| {
            stream_host_rect
                .filter(|r: &Rect| r.get_height() > 0.5)
                .map(|r: Rect| r.get_y() + r.get_height())
        });
        let estimated_stream: Option<f32> = if est_stream_h > 0.5 {
            stream_host_rect.map(|r: Rect| r.get_y() + est_stream_h)
        } else {
            None
        };
        latest_bottom = match (measured_stream, estimated_stream) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
    }
    if latest_bottom.is_none() {
        latest_bottom = tree
            .children_iter(messages_host)
            .rev()
            .filter_map(|cid: NodeId| {
                let node: &SceneNode = tree.get_node(cid)?;
                if node.style_ref().get_layout().get_display() == Display::None {
                    return None;
                }
                let r: Rect = tree.node_screen_bounds(cid)?;
                if r.get_height() > 0.5 {
                    Some(r.get_y() + r.get_height())
                } else {
                    None
                }
            })
            .next();
    }
    Some((latest_bottom, visible_bottom))
}

/// Computes whether the floating Jump to Latest capsule pill should be shown for unread content below the viewport.
///
/// # Arguments
///
/// - `SmartScrollAction` - Active smart auto-scroll decision for the current frame.
/// - `f32` - Current vertical scroll offset in logical pixels.
/// - `f32` - Visible scroll viewport height in logical pixels.
/// - `f32` - Total scrollable content height in logical pixels.
/// - `bool` - Whether new streaming tokens or messages exist below the current view.
///
/// # Returns
///
/// - `bool` - `true` when the floating Jump to Latest capsule should be visible.
#[must_use]
pub(crate) fn compute_chat_has_unread_below(
    action: SmartScrollAction,
    scroll_y: f32,
    viewport_h: f32,
    content_h: f32,
    has_new_content: bool,
) -> bool {
    if action == SmartScrollAction::FollowBottom || !has_new_content {
        return false;
    }
    let max_scroll_y: f32 = (content_h - viewport_h).max(0.0);
    if max_scroll_y <= CHAT_UNREAD_PILL_THRESHOLD_PX {
        return false;
    }
    (max_scroll_y - scroll_y).max(0.0) > CHAT_UNREAD_PILL_THRESHOLD_PX
}

/// Returns whether the chat scroll container has more than `threshold_px` of remaining downward scroll travel.
///
/// # Arguments
///
/// - `f32` - Current vertical scroll offset in logical pixels.
/// - `f32` - Maximum vertical scroll offset in logical pixels.
/// - `f32` - Hysteresis overhang threshold in logical pixels.
///
/// # Returns
///
/// - `bool` - `true` only when the container overflows and sits further than `threshold_px` above physical bottom.
#[must_use]
pub(crate) fn chat_scroll_can_advance_down_with_threshold(
    scroll_y: f32,
    max_scroll_y: f32,
    threshold_px: f32,
) -> bool {
    if !scroll_y.is_finite() || !max_scroll_y.is_finite() {
        return false;
    }
    let margin: f32 = if threshold_px.is_finite() {
        threshold_px.max(0.0)
    } else {
        CHAT_UNREAD_PILL_THRESHOLD_PX
    };
    max_scroll_y > margin && (max_scroll_y - scroll_y).max(0.0) > margin
}

/// Returns `true` when any node in `roots` contains a currently visible fullscreen `NodeKind::Portal` (`z_index >= Z_INDEX_FULLSCREEN`).
///
/// # Arguments
///
/// - `&SceneTree` - Active retained scene tree.
/// - `&[NodeId]` - Candidate ancestor subtree root handles.
///
/// # Returns
///
/// - `bool` - `true` when at least one active visible fullscreen portal is nested beneath `roots`.
#[must_use]
fn tree_has_visible_fullscreen_portal_in_subtrees(tree: &SceneTree, roots: &[NodeId]) -> bool {
    if roots.is_empty() {
        return false;
    }
    for &portal_id in tree.portal_nodes().iter() {
        let Some(pnode) = tree.get_node(portal_id) else {
            continue;
        };
        let pstyle: &Style = pnode.style_ref();
        if pstyle.get_layout().get_display() == Display::None
            || pstyle.get_paint().get_opacity() <= 0.0
            || pstyle.get_layout().get_z_index() < Z_INDEX_FULLSCREEN
            || !tree.has_children(portal_id)
        {
            continue;
        }
        let mut cursor: Option<NodeId> = Some(portal_id);
        while let Some(cur_id) = cursor {
            if roots.contains(&cur_id) {
                return true;
            }
            cursor = tree.get_node(cur_id).and_then(SceneNode::parent_id);
        }
    }
    false
}

/// Reparents any outgoing child of `host` that currently owns an active visible fullscreen portal into `parking_host` so `replace_children_safe` or hiding `host` never closes the user's fullscreen viewer.
///
/// # Arguments
///
/// - `&SceneHandle` - Active scene handle.
/// - `NodeId` - Source container whose children are about to be replaced or hidden.
/// - `NodeId` - Always-visible zero-size parking container retaining live fullscreen owners until dismissed.
/// - `&[NodeId]` - Replacement children that will remain mounted under `host`.
fn park_fullscreen_subtrees_from_host(
    scene: &SceneHandle,
    host: NodeId,
    parking_host: NodeId,
    keep_children: &[NodeId],
) {
    scene.with_write(
        |tree: &mut SceneTree| {
            let outgoing: Vec<NodeId> = tree
                .children_iter(host)
                .filter(|cid: &NodeId| !keep_children.contains(cid))
                .collect();
            for child_id in outgoing.into_iter() {
                if tree_has_visible_fullscreen_portal_in_subtrees(tree, &[child_id]) {
                    tree.append_child(parking_host, child_id);
                }
            }
        },
        (),
    );
}

/// Schedules a coalesced post-layout check to sync measured top chrome heights and clear stale jump-to-latest state.
///
/// # Arguments
///
/// - `&Context` - Active UI context owning the timeout queue and scene handle.
/// - `&Rc<Cell<(u64, u8)>>` - Shared slot storing `(timer_id, remaining_ticks)` so already-armed timers extend without reallocating.
/// - `&Rc<Cell<(f32, f32, f32, f32)>>` - Last applied `(mode_banner_h, inspector_h, dock_h, scroll_content_h)` metrics.
/// - `[NodeId; 6]` - Watched `[mode_banner_host, inspector_host, composer_dock, stream_scroll_node, messages_host, streaming_host]` handles.
/// - `(Signal<u64>, Signal<bool>, Signal<bool>)` - Tuple of `(layout_resync_sig, has_unread_below_sig, streaming_sig)`.
/// - `u8` - Remaining post-layout follow-up ticks allowed before stopping.
fn schedule_chat_layout_resync(
    ctx: &Context,
    timer_state: &Rc<Cell<(u64, u8)>>,
    applied_metrics: &Rc<Cell<(f32, f32, f32, f32)>>,
    nodes: [NodeId; 6],
    signals: (Signal<u64>, Signal<bool>, Signal<bool>),
    remaining_ticks: u8,
) {
    let (prev_tid, prev_rem): (u64, u8) = timer_state.get();
    if remaining_ticks == 0 {
        timer_state.set((0, 0));
        ctx.cancel_timeout(prev_tid);
        return;
    }
    if prev_tid != 0 {
        timer_state.set((prev_tid, prev_rem.max(remaining_ticks)));
        return;
    }
    let ctx_cb: Context = ctx.clone();
    let timer_cb: Rc<Cell<(u64, u8)>> = Rc::clone(timer_state);
    let metrics_cb: Rc<Cell<(f32, f32, f32, f32)>> = Rc::clone(applied_metrics);
    let next_tid: u64 = ctx.schedule_timeout(CHAT_LAYOUT_RESYNC_DELAY_MS, move || {
        let (_, ticks_left): (u64, u8) = timer_cb.replace((0, 0));
        if ticks_left == 0 {
            return;
        }
        let (resync_sig, unread_sig, is_streaming_sig): (Signal<u64>, Signal<bool>, Signal<bool>) =
            signals;
        let is_streaming_now: bool = is_streaming_sig.get_untracked();
        let unread_thresh_px: f32 = resolve_chat_unread_threshold_px(unread_sig.get_untracked());
        let cached_dock_prev: f32 = metrics_cb.get().2;
        let (
            (cur_banner, cur_insp, cur_dock, cur_content),
            (has_offscreen_below, scroll_dirty, animating),
        ): ChatLayoutResyncSample = ctx_cb.get_scene().with_read(
            |tree: &SceneTree| {
                let measure_visible: fn(&SceneTree, NodeId, bool) -> f32 =
                    |t_ref: &SceneTree, nid: NodeId, require_pointer: bool| -> f32 {
                        t_ref
                            .get_node(nid)
                            .filter(|n: &&SceneNode| {
                                let st: &Style = n.style_ref();
                                st.get_layout().get_display() != Display::None
                                    && (!require_pointer
                                        || st.get_paint().get_pointer_events()
                                            != PointerEvents::None)
                            })
                            .map(|n: &SceneNode| {
                                n.get_layout_box().get_bounds().get_height().max(0.0)
                            })
                            .unwrap_or(0.0)
                    };
                let banner_h: f32 = measure_visible(tree, nodes[0], false);
                let insp_h: f32 = measure_visible(tree, nodes[1], true);
                let dock_h: f32 = measure_visible(tree, nodes[2], false);
                let dirty_layout_mask: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                let (content_h, can_down, is_dirty): (f32, bool, bool) = tree
                    .get_node(nodes[3])
                    .map(|n: &SceneNode| {
                        let lb: LayoutBox = n.get_layout_box();
                        let ch: f32 = lb.get_content_size().get_height().max(0.0);
                        let max_sy: f32 = (ch - lb.get_bounds().get_height()).max(0.0);
                        (
                            ch,
                            chat_scroll_can_advance_down_with_threshold(
                                lb.get_scroll_offset().get_y(),
                                max_sy,
                                unread_thresh_px,
                            ),
                            n.get_dirty().intersects(dirty_layout_mask),
                        )
                    })
                    .unwrap_or((0.0, false, false));
                let eff_dock_h: f32 = if dock_h > 1.0 {
                    dock_h
                } else {
                    cached_dock_prev
                };
                let latest_below_vp: Option<bool> = measure_chat_latest_vs_viewport_bottom(
                    tree,
                    (nodes[3], nodes[4], nodes[5], nodes[2]),
                    (eff_dock_h, is_streaming_now, 0.0),
                )
                .map(|(latest_y, vis_bottom): (Option<f32>, f32)| {
                    is_latest_chat_message_below_viewport(latest_y, vis_bottom, unread_thresh_px)
                });
                let actually_below: bool = can_down && latest_below_vp.unwrap_or(true);
                (
                    (banner_h, insp_h, dock_h, content_h),
                    (actually_below, is_dirty, tree.has_active_transitions()),
                )
            },
            ((0.0, 0.0, 0.0, 0.0), (false, false, false)),
        );
        let (prev_banner, prev_insp, prev_dock, prev_content): (f32, f32, f32, f32) =
            metrics_cb.get();
        let stable_dock: f32 = if cur_dock > 1.0 { cur_dock } else { prev_dock };
        let geom_changed: bool = (cur_banner - prev_banner).abs() > CHAT_LAYOUT_RESYNC_EPS_PX
            || (cur_insp - prev_insp).abs() > CHAT_LAYOUT_RESYNC_EPS_PX
            || (stable_dock - prev_dock).abs() > CHAT_LAYOUT_RESYNC_EPS_PX
            || (cur_content - prev_content).abs() > CHAT_LAYOUT_RESYNC_EPS_PX;
        let stale_unread: bool =
            unread_sig.get_untracked() && !scroll_dirty && !has_offscreen_below;
        if stale_unread {
            let _: bool = unread_sig.set_if_changed(false);
        }
        if geom_changed || stale_unread {
            metrics_cb.set((cur_banner, cur_insp, stable_dock, cur_content));
            let next_tick: u64 = resync_sig.get_untracked().wrapping_add(1);
            let _: bool = resync_sig.set_if_changed(next_tick);
        }
        let keep_polling: bool = [geom_changed, animating, scroll_dirty]
            .into_iter()
            .any(|flag: bool| flag);
        let next_ticks: u8 = ticks_left - 1;
        if next_ticks > 0 && keep_polling {
            schedule_chat_layout_resync(
                &ctx_cb,
                &timer_cb,
                &metrics_cb,
                nodes,
                signals,
                next_ticks,
            );
        }
    });
    timer_state.set((next_tid, remaining_ticks));
}

/// Flushes any accumulated consecutive call identifiers into either a `CallBurst` or `SingleCall` render unit.
///
/// # Arguments
///
/// - `&str` - Stable message or live-stream group prefix.
/// - `&mut Vec<ChatTimelineRenderUnit>` - Destination render-unit list.
/// - `&mut Vec<String>` - Pending consecutive call identifier buffer.
/// - `usize` - Starting timeline segment index for the pending burst.
fn flush_pending_call_burst(
    group_prefix: &str,
    units: &mut Vec<ChatTimelineRenderUnit>,
    buf: &mut Vec<String>,
    start_idx: usize,
) {
    if buf.len() >= 2 {
        let ids: Vec<String> = take(buf);
        units.push(ChatTimelineRenderUnit::CallBurst {
            group_id: format!("{group_prefix}:burst:{start_idx}"),
            call_ids: ids,
        });
    } else if let Some(single_id) = buf.pop() {
        units.push(ChatTimelineRenderUnit::SingleCall(single_id));
    }
}

/// Groups consecutive runs of two or more visible tool-call segments into compact collapsible burst units while preserving isolated single calls and chronological order.
///
/// # Arguments
///
/// - `&str` - Stable message or live-stream prefix used to construct burst group identifiers.
/// - `&[ChatTimelineSegment]` - Chronological timeline segments to partition.
/// - `&BTreeSet<String>` - Set of resolvable call record identifiers present for this turn.
/// - `bool` - Whether tool call cards are enabled by the active `ChatOutputLevel`.
/// - `bool` - Whether reasoning cards are enabled by the active `ChatOutputLevel`.
///
/// # Returns
///
/// - `Vec<ChatTimelineRenderUnit>` - Ordered sequence of non-call segments, isolated single calls, and collapsed call bursts.
#[must_use]
pub(crate) fn group_timeline_call_bursts(
    group_prefix: &str,
    timeline: &[ChatTimelineSegment],
    available_call_ids: &BTreeSet<String>,
    show_calls: bool,
    show_reasoning: bool,
) -> Vec<ChatTimelineRenderUnit> {
    let mut out: Vec<ChatTimelineRenderUnit> = Vec::with_capacity(timeline.len());
    let mut seen_calls: BTreeSet<&str> = BTreeSet::new();
    let mut pending_calls: Vec<String> = Vec::new();
    let mut pending_start_idx: usize = 0;
    for (seg_idx, seg) in timeline.iter().enumerate() {
        match seg {
            ChatTimelineSegment::Call { call_id } => {
                if show_calls
                    && available_call_ids.contains(call_id.as_str())
                    && seen_calls.insert(call_id.as_str())
                {
                    if pending_calls.is_empty() {
                        pending_start_idx = seg_idx;
                    }
                    pending_calls.push(call_id.clone());
                }
            }
            ChatTimelineSegment::Reasoning { text } => {
                if show_reasoning && !text.trim().is_empty() {
                    flush_pending_call_burst(
                        group_prefix,
                        &mut out,
                        &mut pending_calls,
                        pending_start_idx,
                    );
                    out.push(ChatTimelineRenderUnit::Segment(seg_idx));
                }
            }
            ChatTimelineSegment::Text { markdown } => {
                if !markdown.trim().is_empty() {
                    flush_pending_call_burst(
                        group_prefix,
                        &mut out,
                        &mut pending_calls,
                        pending_start_idx,
                    );
                    out.push(ChatTimelineRenderUnit::Segment(seg_idx));
                }
            }
            ChatTimelineSegment::DynamicBlock { .. } => {
                flush_pending_call_burst(
                    group_prefix,
                    &mut out,
                    &mut pending_calls,
                    pending_start_idx,
                );
                out.push(ChatTimelineRenderUnit::Segment(seg_idx));
            }
        }
    }
    flush_pending_call_burst(
        group_prefix,
        &mut out,
        &mut pending_calls,
        pending_start_idx,
    );
    out
}

/// Groups trailing or unanchored tool-call identifiers into either a single call card or one collapsed burst drawer.
///
/// # Arguments
///
/// - `&str` - Stable message or live-stream prefix used to construct the tail group identifier.
/// - `Vec<String>` - Ordered trailing call record identifiers not already rendered in the timeline.
///
/// # Returns
///
/// - `Option<ChatTimelineRenderUnit>` - `None` when empty, `SingleCall` for one call, or `CallBurst` for two or more calls.
#[must_use]
pub(crate) fn group_trailing_call_burst(
    group_prefix: &str,
    mut trailing_call_ids: Vec<String>,
) -> Option<ChatTimelineRenderUnit> {
    if trailing_call_ids.is_empty() {
        return None;
    }
    if trailing_call_ids.len() == 1 {
        return trailing_call_ids
            .pop()
            .map(ChatTimelineRenderUnit::SingleCall);
    }
    Some(ChatTimelineRenderUnit::CallBurst {
        group_id: format!("{group_prefix}:burst:tail"),
        call_ids: trailing_call_ids,
    })
}

/// Formats an elapsed duration in milliseconds into a compact human-readable label (for example `420ms` or `2.4s`).
///
/// # Arguments
///
/// - `u64` - Duration in milliseconds.
///
/// # Returns
///
/// - `String` - Compact formatted duration string.
#[must_use]
fn format_compact_duration_ms(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms}ms")
    } else {
        let secs: f64 = (ms as f64) / 1000.0;
        format!("{secs:.1}s")
    }
}

/// Estimates the rendered logical height in pixels of streaming Markdown content before the next layout pass settles.
///
/// # Arguments
///
/// - `&str` - Current streaming Markdown content.
/// - `f32` - Available viewport width in logical pixels.
///
/// # Returns
///
/// - `f32` - Conservative estimated content height in logical pixels.
#[must_use]
fn estimate_streaming_content_height(markdown: &str, viewport_w: f32) -> f32 {
    if markdown.trim().is_empty() {
        return 0.0;
    }
    let chars_per_line: f32 = ((viewport_w - 64.0).max(160.0) / 7.5).max(20.0);
    let mut lines: f32 = 0.0;
    for raw_line in markdown.lines() {
        let char_count: usize = raw_line.chars().count();
        if char_count == 0 {
            lines += 0.6;
        } else {
            lines += ((char_count as f32) / chars_per_line).ceil().max(1.0);
        }
    }
    lines * 19.0 + 48.0
}

/// Paints a crisp `14px` semantic execution status indicator (active blue spinner arc, emerald checkmark circle, crimson alert badge, amber waiting ring, or muted cancel badge).
///
/// # Arguments
///
/// - `AgentCallStatus` - Lifecycle status of the execution call.
/// - `Rect` - Target canvas bounding rectangle in logical pixels.
/// - `&mut DisplayList` - Destination GPU display list.
/// - `ThemePalette` - Active theme color palette.
fn draw_call_status_indicator(
    status: AgentCallStatus,
    bounds: Rect,
    dl: &mut DisplayList,
    pal: ThemePalette,
) {
    let side: f32 = bounds.get_width().min(bounds.get_height()).max(10.0);
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let r: f32 = side * 0.5 - 1.0;
    let sw: f32 = (side * 0.115).clamp(1.25, 1.75);
    let ring_rect: Rect = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
    let (accent, _, _): (Color, Color, Color) = call_status_colors(status, pal);
    match status {
        AgentCallStatus::Running => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: ring_rect,
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(r),
                border: Border::new(sw, accent.with_alpha(55)),
            });
            let segs: usize = 10;
            let start_ang: f32 = -PI * 0.5;
            let span_ang: f32 = PI * 1.45;
            let arc_r: f32 = (r - sw * 0.35).max(2.0);
            for step in 0..segs {
                let a0: f32 = start_ang + span_ang * (step as f32 / segs as f32);
                let a1: f32 = start_ang + span_ang * ((step + 1) as f32 / segs as f32);
                dl.push(DrawCommand::Line {
                    from: Point::new(cx + arc_r * a0.cos(), cy + arc_r * a0.sin()),
                    to: Point::new(cx + arc_r * a1.cos(), cy + arc_r * a1.sin()),
                    color: accent,
                    width: sw,
                });
            }
        }
        AgentCallStatus::Succeeded => {
            let fill: Color = ThemeTokens::blend_over(accent.with_alpha(30), pal.get_card());
            dl.push(DrawCommand::FillRoundedRect {
                rect: ring_rect,
                color: fill,
                radius: CornerRadius::all(r),
                border: Border::new(sw, accent),
            });
            dl.push(DrawCommand::Line {
                from: Point::new(cx - r * 0.38, cy + r * 0.04),
                to: Point::new(cx - r * 0.08, cy + r * 0.36),
                color: accent,
                width: sw,
            });
            dl.push(DrawCommand::Line {
                from: Point::new(cx - r * 0.08, cy + r * 0.36),
                to: Point::new(cx + r * 0.42, cy - r * 0.28),
                color: accent,
                width: sw,
            });
        }
        AgentCallStatus::Failed => {
            let fill: Color = ThemeTokens::blend_over(accent.with_alpha(32), pal.get_card());
            dl.push(DrawCommand::FillRoundedRect {
                rect: ring_rect,
                color: fill,
                radius: CornerRadius::all(r),
                border: Border::new(sw, accent),
            });
            dl.push(DrawCommand::Line {
                from: Point::new(cx, cy - r * 0.42),
                to: Point::new(cx, cy + r * 0.08),
                color: accent,
                width: sw,
            });
            dl.push(DrawCommand::Circle {
                center: Point::new(cx, cy + r * 0.38),
                radius: (sw * 0.65).max(0.9),
                color: accent,
            });
        }
        AgentCallStatus::AwaitingApproval => {
            let fill: Color = ThemeTokens::blend_over(accent.with_alpha(34), pal.get_card());
            dl.push(DrawCommand::FillRoundedRect {
                rect: ring_rect,
                color: fill,
                radius: CornerRadius::all(r),
                border: Border::new(sw, accent),
            });
            dl.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: (r * 0.32).max(1.5),
                color: accent,
            });
        }
        AgentCallStatus::Cancelled => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: ring_rect,
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(r),
                border: Border::new(sw, accent),
            });
            dl.push(DrawCommand::Line {
                from: Point::new(cx - r * 0.35, cy + r * 0.35),
                to: Point::new(cx + r * 0.35, cy - r * 0.35),
                color: accent,
                width: sw,
            });
        }
    }
}

/// Resolves and paints a crisp `13px` monochrome category micro-icon matching a tool, MCP, skill, or client call's semantic intent.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Call record whose category and name select the micro-icon.
/// - `Rect` - Target canvas bounding rectangle in logical pixels.
/// - `&mut DisplayList` - Destination GPU display list.
/// - `Color` - Monochrome foreground stroke color.
fn draw_call_category_micro_icon(
    record: &AgentCallRecord,
    bounds: Rect,
    dl: &mut DisplayList,
    color: Color,
) {
    let glyph: AppIconGlyph = match record.get_category() {
        AgentCallCategory::McpCall => AppIconGlyph::Plugins,
        AgentCallCategory::SkillLoad => AppIconGlyph::Rules,
        AgentCallCategory::ClientControl => AppIconGlyph::Gear,
        AgentCallCategory::ToolCall => {
            let lower: String = record.get_name().to_ascii_lowercase();
            if lower == TOOL_RUN_COMMAND
                || CHAT_CALL_ICON_SHELL_KEYS
                    .iter()
                    .any(|kw: &&str| lower.contains(*kw))
            {
                AppIconGlyph::Terminal
            } else if CHAT_CALL_ICON_SEARCH_KEYS
                .iter()
                .any(|kw: &&str| lower.contains(*kw))
            {
                AppIconGlyph::Search
            } else if CHAT_CALL_ICON_MEMORY_KEYS
                .iter()
                .any(|kw: &&str| lower.contains(*kw))
            {
                AppIconGlyph::Memory
            } else if CHAT_CALL_ICON_SWARM_KEYS
                .iter()
                .any(|kw: &&str| lower.contains(*kw))
            {
                AppIconGlyph::Swarm
            } else {
                AppIconGlyph::Files
            }
        }
    };
    draw_app_icon_glyph(glyph, bounds, dl, color);
}

/// Removes abbreviated live vision bracket notices (`[Live Screen Share attached...]` / `[Live Camera attached...]`) composed around [`WireHistoryBuilder::sanitize_assistant_display`].
///
/// # Arguments
///
/// - `&str` - Text already sanitized by [`WireHistoryBuilder::sanitize_assistant_display`].
///
/// # Returns
///
/// - `String` - Clean display-safe Markdown text.
#[must_use]
fn strip_gui_vision_notice_prefixes(text: &str) -> String {
    let prefixes: [&str; 2] = [CHAT_SANITIZE_SCREEN_PREFIX, CHAT_SANITIZE_CAMERA_PREFIX];
    if !prefixes.iter().any(|pfx: &&str| text.contains(*pfx)) {
        return text.to_string();
    }
    let mut kept: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if prefixes.iter().any(|pfx: &&str| trimmed.starts_with(*pfx)) {
            continue;
        }
        let mut cleaned: String = line.to_string();
        for pfx in prefixes.iter() {
            while let Some(pos) = cleaned.find(*pfx) {
                let tail: &str = &cleaned[pos..];
                let end_pos: usize = tail
                    .find(']')
                    .map(|idx: usize| pos + idx + 1)
                    .unwrap_or(cleaned.len());
                cleaned.replace_range(pos..end_pos, "");
            }
        }
        kept.push(cleaned);
    }
    WireHistoryBuilder::sanitize_assistant_display(&kept.join("\n"))
}

/// Sanitizes persisted or live-streaming chat message content for display via [`WireHistoryBuilder::sanitize_assistant_display`] so internal wire notices, system reminders, Swarm/Goal/Loop prompts, and subagent dispatch fences never render visibly in chat bubbles.
///
/// # Arguments
///
/// - `&str` - Raw stored or live-streaming chat Markdown text.
/// - `bool` - `true` when sanitizing an in-flight streaming buffer.
///
/// # Returns
///
/// - `String` - Clean display-ready Markdown free of internal agent protocol artifacts.
#[must_use]
pub(crate) fn sanitize_chat_message_for_display(raw: &str, streaming: bool) -> String {
    let base_clean: String = if streaming {
        let no_sentinels: String = SwarmBoardEngine::strip_sentinel_markers_streaming(raw);
        WireHistoryBuilder::sanitize_assistant_display(no_sentinels.as_str())
    } else {
        WireHistoryBuilder::sanitize_assistant_display(raw)
    };
    strip_gui_vision_notice_prefixes(base_clean.as_str())
}

/// Maps an [`AgentCallStatus`] to its canonical semantic [`EuvTone`].
///
/// # Arguments
///
/// - `AgentCallStatus` - Lifecycle status of a call or burst.
///
/// # Returns
///
/// - `EuvTone` - Matching semantic badge or trace span tone.
#[must_use]
fn call_status_to_tone(status: AgentCallStatus) -> EuvTone {
    match status {
        AgentCallStatus::Running => EuvTone::Primary,
        AgentCallStatus::Succeeded => EuvTone::Success,
        AgentCallStatus::Failed => EuvTone::Destructive,
        AgentCallStatus::AwaitingApproval => EuvTone::Warning,
        AgentCallStatus::Cancelled => EuvTone::Neutral,
    }
}

/// Parses a call record's JSON argument payload into a JSON object map when valid.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record whose `arguments_json` should be inspected.
///
/// # Returns
///
/// - `Option<Map<String, Value>>` - Parsed JSON argument object when present and valid.
#[must_use]
fn parse_call_args_object(record: &AgentCallRecord) -> Option<Map<String, Value>> {
    let trimmed: &str = record.get_arguments_json().trim();
    if trimmed.is_empty() {
        return None;
    }
    from_str::<Value>(trimmed)
        .ok()
        .and_then(|val: Value| val.as_object().cloned())
}

/// Looks up the first non-empty trimmed string field matching `keys` inside a JSON object map.
///
/// # Arguments
///
/// - `&'a Map<String, Value>` - Parsed JSON argument map.
/// - `&[&str]` - Candidate field keys in priority order.
///
/// # Returns
///
/// - `Option<&'a str>` - First non-empty string value found.
#[must_use]
fn call_arg_str<'a>(obj: &'a Map<String, Value>, keys: &[&str]) -> Option<&'a str> {
    for key in keys.iter() {
        if let Some(val) = obj.get(*key).and_then(|v: &Value| v.as_str()) {
            let trimmed: &str = val.trim();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

/// Extracts the primary workspace file path argument from file-oriented tool calls (`read_file`, `edit_file`, `write_file`, `list_directory`).
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record to inspect.
///
/// # Returns
///
/// - `Option<String>` - Trimmed file or directory path when present.
#[must_use]
fn extract_call_file_path(record: &AgentCallRecord) -> Option<String> {
    let obj: Map<String, Value> = parse_call_args_object(record)?;
    call_arg_str(
        &obj,
        &[
            CHAT_CALL_ARG_KEY_PATH,
            CHAT_CALL_ARG_KEY_FILE_PATH,
            JKEY_REL_PATH,
        ],
    )
    .map(str::to_string)
}

/// Extracts `(old_text, new_text, added_lines, removed_lines)` from an `edit_file` call's JSON arguments.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record to inspect.
///
/// # Returns
///
/// - `Option<(String, String, usize, usize)>` - Original text, replacement text, added line count, and removed line count when both sides exist.
#[must_use]
fn extract_edit_diff_pair(record: &AgentCallRecord) -> Option<(String, String, usize, usize)> {
    let obj: Map<String, Value> = parse_call_args_object(record)?;
    let pairs: [(&str, &str); 3] = [
        (CHAT_CALL_ARG_KEY_OLD_STRING, CHAT_CALL_ARG_KEY_NEW_STRING),
        (CHAT_CALL_ARG_KEY_OLD_TEXT, CHAT_CALL_ARG_KEY_NEW_TEXT),
        (CHAT_CALL_ARG_KEY_TARGET, CHAT_CALL_ARG_KEY_REPLACEMENT),
    ];
    for (old_k, new_k) in pairs.iter() {
        if let (Some(old_s), Some(new_s)) = (
            obj.get(*old_k).and_then(|v: &Value| v.as_str()),
            obj.get(*new_k).and_then(|v: &Value| v.as_str()),
        ) {
            let old_lines: Vec<&str> = old_s.lines().collect();
            let new_lines: Vec<&str> = new_s.lines().collect();
            let common_prefix: usize = old_lines
                .iter()
                .zip(new_lines.iter())
                .take_while(|(a, b): &(&&str, &&str)| a == b)
                .count();
            let common_suffix: usize = old_lines[common_prefix..]
                .iter()
                .rev()
                .zip(new_lines[common_prefix..].iter().rev())
                .take_while(|(a, b): &(&&str, &&str)| a == b)
                .count();
            let removed: usize = old_lines
                .len()
                .saturating_sub(common_prefix + common_suffix);
            let added: usize = new_lines
                .len()
                .saturating_sub(common_prefix + common_suffix);
            return Some((old_s.to_string(), new_s.to_string(), added, removed));
        }
    }
    None
}

/// Checks whether a tool call's arguments JSON is blank or an empty object/array (`{}` / `[]`).
///
/// # Arguments
///
/// - `&str` - Raw arguments JSON text.
///
/// # Returns
///
/// - `bool` - `true` when the input carries no meaningful fields and can be omitted in Formatted mode.
#[must_use]
fn is_empty_json_payload(raw: &str) -> bool {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty()
        || trimmed == CHAT_CALL_EMPTY_JSON_OBJ
        || trimmed == CHAT_CALL_EMPTY_JSON_ARR
    {
        return true;
    }
    match from_str::<Value>(trimmed) {
        Ok(Value::Object(map)) => map.is_empty(),
        Ok(Value::Array(arr)) => arr.is_empty(),
        Ok(Value::Null) => true,
        _ => false,
    }
}

/// Returns `true` when a burst of call records includes any swarm or sub-agent delegation tool call.
///
/// # Arguments
///
/// - `&[&AgentCallRecord]` - Ordered records inside the call burst.
///
/// # Returns
///
/// - `bool` - `true` when the Swarm glyph should lead the burst header instead of a generic execution status indicator.
#[must_use]
fn burst_contains_swarm_call(records: &[&AgentCallRecord]) -> bool {
    records.iter().any(|rec: &&AgentCallRecord| {
        let lower: String = rec.get_name().to_ascii_lowercase();
        lower == HARNESS_TOOL_SPAWN_SUBAGENT
            || lower == HARNESS_TOOL_FORK_SUBAGENT
            || CHAT_CALL_ICON_SWARM_KEYS
                .iter()
                .any(|kw: &&str| lower.contains(*kw))
    })
}

/// Splits an [`AgentCallRecord`] into a localized human-readable action verb and concise single-line detail string for redesigned tool-call rows.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record to summarize.
/// - `AppLocale` - Active UI locale for localized action verbs.
///
/// # Returns
///
/// - `(String, String)` - Pair of single-line `(verb, detail)` strings.
#[must_use]
pub(crate) fn split_call_verb_and_detail_localized(
    record: &AgentCallRecord,
    locale: AppLocale,
) -> (String, String) {
    let args_obj: Option<Map<String, Value>> = parse_call_args_object(record);
    let raw_name: &str = record.get_name().trim();
    match record.get_category() {
        AgentCallCategory::SkillLoad => {
            let verb: String = t(locale, I18N_KEY_CHAT_CALL_VERB_SKILL).to_string();
            let detail_src: String = args_obj
                .as_ref()
                .and_then(|o: &Map<String, Value>| {
                    call_arg_str(o, &[CHAT_CALL_ARG_KEY_SKILL, CHAT_CALL_ARG_KEY_NAME])
                })
                .map(str::to_string)
                .unwrap_or_else(|| raw_name.to_string());
            return (
                verb,
                collapse_single_line_summary(&detail_src, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
            );
        }
        AgentCallCategory::McpCall => {
            let src: &str = record.get_source_label().trim();
            let verb: String = if src.is_empty() {
                t(locale, I18N_KEY_INSPECTOR_FILTER_MCP).to_string()
            } else {
                collapse_single_line_summary(src, 32)
            };
            let key_arg: Option<&str> = args_obj.as_ref().and_then(|o: &Map<String, Value>| {
                call_arg_str(
                    o,
                    &[
                        CHAT_CALL_ARG_KEY_PATH,
                        CHAT_CALL_ARG_KEY_FILE_PATH,
                        CHAT_CALL_ARG_KEY_QUERY,
                        CHAT_CALL_ARG_KEY_PATTERN,
                        CHAT_CALL_ARG_KEY_URL,
                        JKEY_COMMAND,
                        CHAT_CALL_ARG_KEY_NAME,
                    ],
                )
            });
            let detail: String = match key_arg {
                Some(arg) => format!("{raw_name}{CHAT_CALL_TARGET_SEP}{arg}"),
                None => raw_name.to_string(),
            };
            return (
                verb,
                collapse_single_line_summary(&detail, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
            );
        }
        AgentCallCategory::ToolCall | AgentCallCategory::ClientControl => {}
    }
    let lower: String = raw_name.to_ascii_lowercase();
    if lower == TOOL_READ_FILE {
        let verb: String = t(locale, I18N_KEY_CHAT_CALL_VERB_READ).to_string();
        let mut detail: String = extract_call_file_path(record).unwrap_or_default();
        if let Some(ref obj) = args_obj {
            let start_ln: Option<u64> = obj
                .get(CHAT_CALL_ARG_KEY_START_LINE)
                .and_then(|v: &Value| v.as_u64());
            let end_ln: Option<u64> = obj
                .get(CHAT_CALL_ARG_KEY_END_LINE)
                .and_then(|v: &Value| v.as_u64());
            if let (Some(s), Some(e)) = (start_ln, end_ln)
                && !detail.is_empty()
            {
                detail = format!("{detail}:{s}-{e}");
            }
        }
        return (
            verb,
            collapse_single_line_summary(&detail, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        );
    }
    if lower == TOOL_EDIT_FILE {
        let verb: String = t(locale, I18N_KEY_CHAT_CALL_VERB_EDIT).to_string();
        let path_str: String = extract_call_file_path(record).unwrap_or_default();
        let detail: String = if let Some((_, _, added, removed)) = extract_edit_diff_pair(record) {
            if path_str.is_empty() {
                format!("+{added} -{removed}")
            } else {
                format!("{path_str} +{added} -{removed}")
            }
        } else {
            path_str
        };
        return (
            verb,
            collapse_single_line_summary(&detail, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        );
    }
    if lower == TOOL_WRITE_FILE {
        let verb: String = t(locale, I18N_KEY_CHAT_CALL_VERB_WRITE).to_string();
        let detail: String = extract_call_file_path(record).unwrap_or_default();
        return (
            verb,
            collapse_single_line_summary(&detail, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        );
    }
    if lower == TOOL_SEARCH_FILES {
        let verb: String = t(locale, I18N_KEY_CHAT_CALL_VERB_SEARCH).to_string();
        let query: &str = args_obj
            .as_ref()
            .and_then(|o: &Map<String, Value>| {
                call_arg_str(o, &[CHAT_CALL_ARG_KEY_QUERY, CHAT_CALL_ARG_KEY_PATTERN])
            })
            .unwrap_or("");
        let path_opt: Option<&str> = args_obj.as_ref().and_then(|o: &Map<String, Value>| {
            call_arg_str(o, &[CHAT_CALL_ARG_KEY_PATH, CHAT_CALL_ARG_KEY_FILE_PATH])
        });
        let detail: String = match (query.is_empty(), path_opt) {
            (false, Some(p)) => format!("{query}{CHAT_CALL_TARGET_SEP}{p}"),
            (false, None) => query.to_string(),
            (true, Some(p)) => p.to_string(),
            (true, None) => String::new(),
        };
        return (
            verb,
            collapse_single_line_summary(&detail, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        );
    }
    if lower == TOOL_LIST_DIRECTORY {
        let verb: String = t(locale, I18N_KEY_CHAT_CALL_VERB_LIST).to_string();
        let detail: String = extract_call_file_path(record).unwrap_or_default();
        return (
            verb,
            collapse_single_line_summary(&detail, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        );
    }
    if lower == TOOL_RUN_COMMAND {
        let verb: String = t(locale, I18N_KEY_CHAT_CALL_VERB_SHELL).to_string();
        let cmd: String = args_obj
            .as_ref()
            .and_then(|o: &Map<String, Value>| call_arg_str(o, &[JKEY_COMMAND]))
            .map(|c: &str| {
                let collapsed: String =
                    collapse_single_line_summary(c, CHAT_CALL_HEADER_DETAIL_MAX_CHARS);
                if collapsed.starts_with('$') {
                    collapsed
                } else {
                    format!("$ {collapsed}")
                }
            })
            .unwrap_or_default();
        return (verb, cmd);
    }
    if lower == HARNESS_TOOL_SPAWN_SUBAGENT || lower == HARNESS_TOOL_FORK_SUBAGENT {
        let verb: String = t(locale, I18N_KEY_CHAT_CALL_VERB_SUBAGENT).to_string();
        let agent: Option<&str> = args_obj.as_ref().and_then(|o: &Map<String, Value>| {
            call_arg_str(o, &[CHAT_CALL_ARG_KEY_AGENT_NAME, CHAT_CALL_ARG_KEY_NAME])
        });
        let task: Option<&str> = args_obj.as_ref().and_then(|o: &Map<String, Value>| {
            call_arg_str(o, &[CHAT_CALL_ARG_KEY_TASK, CHAT_CALL_ARG_KEY_BRIEF])
        });
        let detail: String = match (agent, task) {
            (Some(a), Some(tk)) => {
                format!("@{}{CHAT_CALL_TARGET_SEP}{tk}", a.trim_start_matches('@'))
            }
            (Some(a), None) => format!("@{}", a.trim_start_matches('@')),
            (None, Some(tk)) => tk.to_string(),
            (None, None) => String::new(),
        };
        return (
            verb,
            collapse_single_line_summary(&detail, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        );
    }
    if lower == TOOL_LOAD_SKILL {
        let verb: String = t(locale, I18N_KEY_CHAT_CALL_VERB_SKILL).to_string();
        let detail: String = args_obj
            .as_ref()
            .and_then(|o: &Map<String, Value>| {
                call_arg_str(o, &[CHAT_CALL_ARG_KEY_SKILL, CHAT_CALL_ARG_KEY_NAME])
            })
            .unwrap_or("")
            .to_string();
        return (
            verb,
            collapse_single_line_summary(&detail, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        );
    }
    let (base_verb, base_detail): (String, String) = split_call_verb_and_detail(record);
    if !base_detail.is_empty() {
        return (base_verb, base_detail);
    }
    let fallback_arg: String = args_obj
        .as_ref()
        .and_then(|o: &Map<String, Value>| {
            call_arg_str(
                o,
                &[
                    CHAT_CALL_ARG_KEY_PATH,
                    CHAT_CALL_ARG_KEY_FILE_PATH,
                    CHAT_CALL_ARG_KEY_QUERY,
                    CHAT_CALL_ARG_KEY_URL,
                    JKEY_COMMAND,
                    CHAT_CALL_ARG_KEY_NAME,
                ],
            )
        })
        .map(|s: &str| collapse_single_line_summary(s, CHAT_CALL_HEADER_DETAIL_MAX_CHARS))
        .unwrap_or_default();
    (base_verb, fallback_arg)
}

/// Builds a concise, human-readable summary string for a multi-call execution burst (e.g. `"Read 4 files, ran 1 command"`).
///
/// # Arguments
///
/// - `&[&AgentCallRecord]` - Ordered execution records belonging to the burst.
/// - `AppLocale` - Active UI locale.
///
/// # Returns
///
/// - `String` - Concise single-line human summary describing the burst's actions.
#[must_use]
pub(crate) fn build_call_burst_human_summary(
    records: &[&AgentCallRecord],
    locale: AppLocale,
) -> String {
    let mut read_n: usize = 0;
    let mut edit_n: usize = 0;
    let mut search_n: usize = 0;
    let mut shell_n: usize = 0;
    let mut subagent_n: usize = 0;
    let mut mcp_n: usize = 0;
    let mut skill_n: usize = 0;
    let mut other_n: usize = 0;
    for rec in records.iter() {
        match rec.get_category() {
            AgentCallCategory::McpCall => {
                mcp_n += 1;
            }
            AgentCallCategory::SkillLoad => {
                skill_n += 1;
            }
            AgentCallCategory::ToolCall | AgentCallCategory::ClientControl => {
                let lower: String = rec.get_name().to_ascii_lowercase();
                if lower == TOOL_READ_FILE {
                    read_n += 1;
                } else if lower == TOOL_EDIT_FILE || lower == TOOL_WRITE_FILE {
                    edit_n += 1;
                } else if lower == TOOL_SEARCH_FILES || lower == TOOL_LIST_DIRECTORY {
                    search_n += 1;
                } else if lower == TOOL_RUN_COMMAND {
                    shell_n += 1;
                } else if lower == HARNESS_TOOL_SPAWN_SUBAGENT
                    || lower == HARNESS_TOOL_FORK_SUBAGENT
                {
                    subagent_n += 1;
                } else if lower == TOOL_LOAD_SKILL {
                    skill_n += 1;
                } else {
                    other_n += 1;
                }
            }
        }
    }
    let mut parts: Vec<String> = Vec::with_capacity(4);
    let is_english: bool = locale == AppLocale::En;
    if read_n > 0 {
        if is_english {
            let unit: &str = if read_n == 1 {
                CHAT_CALL_WORD_FILE
            } else {
                CHAT_CALL_WORD_FILES
            };
            parts.push(format!(
                "{} {read_n} {unit}",
                t(locale, I18N_KEY_CHAT_CALL_VERB_READ)
            ));
        } else {
            parts.push(format!(
                "{} {read_n}",
                t(locale, I18N_KEY_CHAT_CALL_VERB_READ)
            ));
        }
    }
    if edit_n > 0 {
        if is_english {
            let unit: &str = if edit_n == 1 {
                CHAT_CALL_WORD_FILE
            } else {
                CHAT_CALL_WORD_FILES
            };
            let verb_str: &str = if parts.is_empty() {
                t(locale, I18N_KEY_CHAT_CALL_VERB_EDIT)
            } else {
                CHAT_CALL_WORD_EDITED
            };
            parts.push(format!("{verb_str} {edit_n} {unit}"));
        } else {
            parts.push(format!(
                "{} {edit_n}",
                t(locale, I18N_KEY_CHAT_CALL_VERB_EDIT)
            ));
        }
    }
    if shell_n > 0 {
        if is_english {
            let unit: &str = if shell_n == 1 {
                CHAT_CALL_WORD_COMMAND
            } else {
                CHAT_CALL_WORD_COMMANDS
            };
            let verb_str: &str = if parts.is_empty() {
                t(locale, I18N_KEY_CHAT_CALL_VERB_SHELL)
            } else {
                CHAT_CALL_WORD_RAN
            };
            parts.push(format!("{verb_str} {shell_n} {unit}"));
        } else {
            parts.push(format!(
                "{} {shell_n}",
                t(locale, I18N_KEY_CHAT_CALL_VERB_SHELL)
            ));
        }
    }
    if search_n > 0 {
        if is_english {
            let verb_str: &str = if parts.is_empty() {
                t(locale, I18N_KEY_CHAT_CALL_VERB_SEARCH)
            } else {
                CHAT_CALL_WORD_SEARCHED
            };
            parts.push(format!("{verb_str} {search_n}"));
        } else {
            parts.push(format!(
                "{} {search_n}",
                t(locale, I18N_KEY_CHAT_CALL_VERB_SEARCH)
            ));
        }
    }
    if subagent_n > 0 {
        parts.push(format!(
            "{} {subagent_n}",
            t(locale, I18N_KEY_CHAT_CALL_VERB_SUBAGENT)
        ));
    }
    if mcp_n > 0 {
        parts.push(format!(
            "{} {mcp_n}",
            t(locale, I18N_KEY_INSPECTOR_FILTER_MCP)
        ));
    }
    if skill_n > 0 {
        parts.push(format!(
            "{} {skill_n}",
            t(locale, I18N_KEY_CHAT_CALL_VERB_SKILL)
        ));
    }
    if other_n > 0 {
        let unit: &str = t(locale, I18N_KEY_CHAT_RUN_DETAILS_CALLS_SUFFIX);
        parts.push(format!("{other_n} {unit}"));
    }
    if parts.is_empty() {
        let unit: &str = t(locale, I18N_KEY_CHAT_RUN_DETAILS_CALLS_SUFFIX);
        format!("{} {unit}", records.len())
    } else {
        parts.join(CHAT_CALL_BURST_JOIN_SEP)
    }
}

/// Collapses newlines, tabs, and repeated whitespace into a single-line bounded summary with trailing ellipsis when truncated.
///
/// # Arguments
///
/// - `&str` - Raw text that may span multiple lines.
/// - `usize` - Maximum UTF-8 characters retained before appending an ellipsis.
///
/// # Returns
///
/// - `String` - Strict single-line summary string guaranteed to contain no `\r` or `\n`.
#[must_use]
pub(crate) fn collapse_single_line_summary(raw: &str, max_chars: usize) -> String {
    let mut collapsed: String = String::with_capacity(raw.len().min(max_chars.saturating_add(4)));
    let mut prev_space: bool = true;
    let mut char_count: usize = 0;
    let mut truncated: bool = false;
    for ch in raw.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                if char_count >= max_chars {
                    truncated = true;
                    break;
                }
                collapsed.push(' ');
                char_count = char_count.saturating_add(1);
                prev_space = true;
            }
        } else {
            if char_count >= max_chars {
                truncated = true;
                break;
            }
            collapsed.push(ch);
            char_count = char_count.saturating_add(1);
            prev_space = false;
        }
    }
    let trimmed: &str = collapsed.trim_end();
    if truncated {
        format!("{trimmed}…")
    } else {
        trimmed.to_string()
    }
}

/// Splits a call record's display target into a primary action verb and an optional secondary muted detail string for two-tone single-row typography.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record to split.
///
/// # Returns
///
/// - `(String, String)` - Pair of single-line `(primary_verb, secondary_detail)`.
#[must_use]
pub(crate) fn split_call_verb_and_detail(record: &AgentCallRecord) -> (String, String) {
    let full: String = format_call_record_display_target(record);
    if let Some((left, right)) = full.split_once(CHAT_CALL_TARGET_SEP) {
        return (
            collapse_single_line_summary(left, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
            collapse_single_line_summary(right, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        );
    }
    if let Some((left, right)) = full.split_once(' ') {
        return (
            collapse_single_line_summary(left, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
            collapse_single_line_summary(right, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        );
    }
    (
        collapse_single_line_summary(&full, CHAT_CALL_HEADER_DETAIL_MAX_CHARS),
        String::new(),
    )
}

/// Extracts a clean single-line outcome subtitle for failed, approval-awaiting, or concise non-JSON call outputs, never leaking raw JSON prefixes such as `✓ {`.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record whose output should be summarized.
///
/// # Returns
///
/// - `Option<String>` - Single-line truncated outcome summary when meaningful and non-JSON, otherwise `None`.
#[must_use]
fn extract_call_record_outcome_preview(record: &AgentCallRecord) -> Option<String> {
    let status: AgentCallStatus = record.get_status();
    if !matches!(
        status,
        AgentCallStatus::Succeeded | AgentCallStatus::Failed | AgentCallStatus::AwaitingApproval
    ) {
        return None;
    }
    let trimmed: &str = record.get_output_text().trim();
    if trimmed.is_empty() {
        return None;
    }
    let raw_line: String = if let Ok(parsed) = from_str::<Value>(trimmed) {
        let obj: &Map<String, Value> = parsed.as_object()?;
        if record.get_name().as_str() == TOOL_RUN_COMMAND {
            let stderr_first: &str = obj
                .get(JKEY_STDERR)
                .and_then(|v: &Value| v.as_str())
                .and_then(|s: &str| s.lines().find(|ln: &&str| !ln.trim().is_empty()))
                .map(str::trim)
                .unwrap_or("");
            let stdout_first: &str = obj
                .get(JKEY_STDOUT)
                .and_then(|v: &Value| v.as_str())
                .and_then(|s: &str| s.lines().find(|ln: &&str| !ln.trim().is_empty()))
                .map(str::trim)
                .unwrap_or("");
            if status == AgentCallStatus::Failed && !stderr_first.is_empty() {
                stderr_first.to_string()
            } else if !stdout_first.is_empty() {
                stdout_first.to_string()
            } else if !stderr_first.is_empty() {
                stderr_first.to_string()
            } else {
                return None;
            }
        } else if matches!(
            status,
            AgentCallStatus::Failed | AgentCallStatus::AwaitingApproval
        ) {
            call_arg_str(obj, &[CHAT_CALL_ARG_KEY_ERROR, CHAT_CALL_ARG_KEY_MESSAGE])
                .map(str::to_string)
                .unwrap_or_default()
        } else {
            return None;
        }
    } else {
        let first_ln: &str = trimmed
            .lines()
            .find(|ln: &&str| !ln.trim().is_empty())
            .map(str::trim)
            .unwrap_or("");
        if first_ln.is_empty()
            || first_ln.starts_with('{')
            || first_ln.starts_with('[')
            || first_ln.starts_with("```")
        {
            return None;
        }
        let is_file_tool: bool = [
            TOOL_READ_FILE,
            TOOL_WRITE_FILE,
            TOOL_EDIT_FILE,
            TOOL_LIST_DIRECTORY,
        ]
        .contains(&record.get_name().as_str());
        if status == AgentCallStatus::Succeeded && trimmed.lines().count() > 2 && is_file_tool {
            return None;
        }
        first_ln.to_string()
    };
    let clean_line: String =
        collapse_single_line_summary(&raw_line, CHAT_CALL_OUTCOME_PREVIEW_MAX_CHARS);
    if clean_line.is_empty() || clean_line.starts_with('{') || clean_line.starts_with('[') {
        return None;
    }
    if status == AgentCallStatus::Failed {
        Some(format!("{CHAT_CALL_OUTCOME_ERR_PREFIX}{clean_line}"))
    } else {
        Some(clean_line)
    }
}

/// Mounts a single flat-elevation collapsible execution group card summarizing a consecutive burst of two or more tool calls, using hairline `EuvDivider` separation, a single semantic `EuvBadge`, total duration, and an Expand/Collapse All toggle.
///
/// # Arguments
///
/// - `&str` - Stable group identifier stored in `expanded_call_group_ids`.
/// - `&[&AgentCallRecord]` - Ordered tool-call records belonging to this burst.
/// - `bool` - `true` when rendered inside the live streaming turn slot.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted flat-elevation collapsible tool-call burst card handle.
#[must_use]
fn mount_call_burst_drawer(
    group_id: &str,
    records: &[&AgentCallRecord],
    is_live_stream: bool,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let loc: AppLocale = state.active_locale_untracked();
    let expanded_groups_sig: Signal<BTreeSet<String>> = state.get_expanded_call_group_ids();
    let expanded_calls_sig: Signal<BTreeSet<String>> = state.get_expanded_call_ids();
    let init_expanded: bool = expanded_groups_sig
        .try_with_ref_untracked(|set: &BTreeSet<String>| set.contains(group_id))
        .unwrap_or(false);
    let group_expanded_sig: Signal<bool> = Signal::new(init_expanded);
    let owned_records: Vec<AgentCallRecord> = records
        .iter()
        .map(|rec: &&AgentCallRecord| (*rec).clone())
        .collect();
    let all_call_ids: Vec<String> = owned_records
        .iter()
        .map(|rec: &AgentCallRecord| rec.get_id().clone())
        .collect();
    let total: usize = records.len();
    let is_swarm_burst: bool = burst_contains_swarm_call(records);
    let mut running_count: usize = 0;
    let mut awaiting_count: usize = 0;
    let mut failed_count: usize = 0;
    let mut done_count: usize = 0;
    let mut total_ms: u64 = 0;
    let mut distinct_sources: BTreeSet<String> = BTreeSet::new();
    for rec in records.iter() {
        total_ms = total_ms.saturating_add(rec.get_duration_ms());
        let src_trimmed: &str = rec.get_source_label().trim();
        if !src_trimmed.is_empty() {
            let _: bool = distinct_sources.insert(src_trimmed.to_string());
        }
        match rec.get_status() {
            AgentCallStatus::Running => {
                running_count += 1;
            }
            AgentCallStatus::AwaitingApproval => {
                awaiting_count += 1;
            }
            AgentCallStatus::Failed | AgentCallStatus::Cancelled => {
                failed_count += 1;
                done_count += 1;
            }
            AgentCallStatus::Succeeded => {
                done_count += 1;
            }
        }
    }
    let agg_status: AgentCallStatus = if awaiting_count > 0 {
        AgentCallStatus::AwaitingApproval
    } else if running_count > 0 {
        AgentCallStatus::Running
    } else if failed_count > 0 {
        AgentCallStatus::Failed
    } else {
        AgentCallStatus::Succeeded
    };
    let dur_text: String = if total_ms > 0 {
        format_compact_duration_ms(total_ms)
    } else if is_live_stream || running_count > 0 {
        t(loc, I18N_KEY_CHAT_STREAMING_LIVE).to_string()
    } else {
        format_compact_duration_ms(0)
    };
    let active_running_tool: Option<&str> = records
        .iter()
        .rev()
        .find(|rec: &&&AgentCallRecord| rec.get_status() == AgentCallStatus::Running)
        .map(|rec: &&AgentCallRecord| rec.get_name().as_str());
    let summary_text: String = if let Some(running_name) = active_running_tool {
        format!(
            "{} {running_name}",
            I18nLabels::agent_call_status_badge(loc, AgentCallStatus::Running)
        )
    } else {
        build_call_burst_human_summary(records, loc)
    };
    let a11y_label: String =
        t(loc, I18N_KEY_CHAT_CALL_BURST_EXPAND_A11Y).replace(CHAT_TPL_TOTAL, &total.to_string());
    let shell_radius: f32 = geo.get_radius_lg();
    let lead_icon_style: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_lead = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        if is_swarm_burst {
            let col: Color = if agg_status == AgentCallStatus::Running {
                cur_pal.get_primary()
            } else {
                cur_pal.get_foreground()
            };
            draw_app_icon_glyph(AppIconGlyph::Swarm, bounds, dl, col);
        } else {
            draw_call_status_indicator(agg_status, bounds, dl, cur_pal);
        }
    };
    let badge_label: String = if failed_count > 0 {
        let failed_word: String = t(loc, I18N_KEY_SIDEBAR_STATUS_FAILED).to_lowercase();
        format!("{done_count}/{total} · {failed_count} {failed_word}")
    } else if awaiting_count > 0 || running_count > 0 {
        format!(
            "{} {done_count}/{total}",
            I18nLabels::agent_call_status_badge(loc, agg_status)
        )
    } else {
        format!("{done_count}/{total}")
    };
    let status_badge: NodeId = view! {
        EuvBadge {
            label: badge_label
            tone: call_status_to_tone(agg_status)
            tokens: tokens
        }
    };
    let dur_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(10.5))
        Text::Color(pal.get_muted_foreground())
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let summary_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let init_all_exp: bool = expanded_calls_sig
        .try_with_ref_untracked(|set: &BTreeSet<String>| {
            !all_call_ids.is_empty()
                && all_call_ids
                    .iter()
                    .all(|cid: &String| set.contains(cid.as_str()))
        })
        .unwrap_or(false);
    let expand_all_lbl_sig: Signal<String> = Signal::new(
        if init_all_exp {
            t(loc, I18N_KEY_CHAT_CALL_COLLAPSE_ALL)
        } else {
            t(loc, I18N_KEY_CHAT_CALL_EXPAND_ALL)
        }
        .to_string(),
    );
    let ghost_btn_idle: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, false, false);
    let ghost_btn_hov: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, true, false);
    let exp_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(22.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(0.0, 7.0, 0.0, 7.0))
        Paint::Background(ghost_btn_idle.get_bg())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::Cursor(CursorIcon::Pointer)
        Interact::StopEvent(Toggle::On)
        Flex::Shrink(FlexFactor::None)
    };
    let exp_btn_hover: PaintStyle = style! {
        Paint::Background(ghost_btn_hov.get_bg())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    let exp_txt_style: Style = style! {
        Text::Size(Length::Number(10.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Clip)
        Interact::PointerEvents(PointerEvents::None)
    };
    let all_ids_click: Vec<String> = all_call_ids.clone();
    let all_ids_watch: Vec<String> = all_call_ids;
    let gid_exp_all: String = group_id.to_string();
    let st_exp_all: AgentClientState = state.clone();
    let exp_all_a11y: String = t(loc, I18N_KEY_CHAT_CALL_EXPAND_ALL).to_string();
    let mut exp_all_text_node: NodeId = NodeId::default();
    let exp_all_btn: NodeId = view! {
        row {
            style: exp_btn_style
            role: A11yRole::Button
            a11y_label: exp_all_a11y
            on_click: move |_: &Event| {
                let currently_all: bool = st_exp_all
                    .get_expanded_call_ids()
                    .try_with_ref_untracked(|set: &BTreeSet<String>| {
                        !all_ids_click.is_empty()
                            && all_ids_click
                                .iter()
                                .all(|cid: &String| set.contains(cid.as_str()))
                    })
                    .unwrap_or(false);
                let target_expanded: bool = !currently_all;
                if target_expanded {
                    let grp_open: bool = st_exp_all
                        .get_expanded_call_group_ids()
                        .try_with_ref_untracked(|set: &BTreeSet<String>| {
                            set.contains(gid_exp_all.as_str())
                        })
                        .unwrap_or(false);
                    if !grp_open {
                        st_exp_all.toggle_call_group_expanded(&gid_exp_all);
                    }
                }
                st_exp_all.set_call_records_expanded_batch(&all_ids_click, target_expanded);
            }
            text {
                node_ref: exp_all_text_node
                style: exp_txt_style
                { expand_all_lbl_sig.get_untracked() }
            }
        }
    };
    let chev_style: Style = style! {
        Width::Size(Length::Number(12.0))
        Height::Size(Length::Number(12.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
        let mapped: Color = UiThemeState::live_tokens_untracked(tokens)
            .get_palette()
            .get_muted_foreground();
        let chev_key: &'static str = if group_expanded_sig.get_untracked() {
            ICON_KEY_CHEVRON_DOWN
        } else {
            ICON_KEY_CHEVRON_RIGHT
        };
        draw_exquisite_icon_by_key(chev_key, bounds, dl, mapped);
    };
    let gid_toggle: String = group_id.to_string();
    let gid_watch: String = group_id.to_string();
    let st_toggle: AgentClientState = state.clone();
    let on_toggle = move |_: &Event| {
        st_toggle.toggle_call_group_expanded(&gid_toggle);
    };
    let hdr_idle: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, false, false);
    let hdr_hov: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, true, false);
    let header_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(8.0))
        Space::Padding(Edges::new(8.0, 10.0, 8.0, 10.0))
        Paint::Background(hdr_idle.get_bg())
        Paint::Radius(Length::Number(shell_radius))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let header_hover: PaintStyle = style! {
        Paint::Background(hdr_hov.get_bg())
        Paint::Radius(Length::Number(shell_radius))
    }
    .get_paint();
    let mut chev_node: NodeId = NodeId::default();
    let header_row: NodeId = view! {
        row {
            style: header_style
            role: A11yRole::Button
            a11y_label: a11y_label
            on_click: on_toggle
            canvas {
                style: lead_icon_style
                painter: paint_lead
            }
            text {
                style: summary_style
                { summary_text }
            }
            { status_badge }
            text {
                style: dur_style
                { dur_text.clone() }
            }
            { exp_all_btn }
            canvas {
                node_ref: chev_node
                style: chev_style
                painter: paint_chev
            }
        }
    };
    let st_body: AgentClientState = state.clone();
    let footer_dur: String = dur_text;
    let footer_src_count: usize = distinct_sources.len();
    let build_burst_body = move || -> Vec<NodeId> {
        if !group_expanded_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let body_loc: AppLocale = st_body.active_locale_untracked();
        let mut out_nodes: Vec<NodeId> = Vec::with_capacity(owned_records.len() * 2 + 2);
        out_nodes.push(view! {
            EuvDivider {
                tokens: live_tok
            }
        });
        for (idx, rec) in owned_records.iter().enumerate() {
            if idx > 0 {
                out_nodes.push(view! {
                    EuvDivider {
                        tokens: live_tok
                    }
                });
            }
            out_nodes.push(mount_call_record_branch(rec, &st_body, live_tok, true));
        }
        out_nodes.push(view! {
            EuvDivider {
                tokens: live_tok
            }
        });
        let calls_unit: &str = t(body_loc, I18N_KEY_CHAT_RUN_DETAILS_CALLS_SUFFIX);
        let footer_summary: String = if footer_src_count > 1 {
            format!(
                "{footer_dur}{CHAT_TELE_SEP}{done_count}/{total} {calls_unit}{CHAT_TELE_SEP}{footer_src_count}x"
            )
        } else {
            format!("{footer_dur}{CHAT_TELE_SEP}{done_count}/{total} {calls_unit}")
        };
        let footer_text_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(10.5))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        let footer_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Padding(Edges::new(5.0, 10.0, 6.0, 10.0))
            Flex::Shrink(FlexFactor::None)
        };
        out_nodes.push(view! {
            row {
                style: footer_row_style
                a11y_label: CHAT_CALL_TREE_FOOTER_A11Y
                text {
                    style: footer_text_style
                    { footer_summary }
                }
            }
        });
        mark_chat_nodes_theme_owned(&out_nodes);
        out_nodes
    };
    let body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(0.0))
        Flex::Shrink(FlexFactor::None)
        if init_expanded { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let body_col: NodeId = view! {
        column {
            style: body_style
            bind_children: build_burst_body
        }
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(0.0))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(shell_radius))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
    };
    let card_node: NodeId = view! {
        column {
            style: card_style
            { header_row }
            { body_col }
        }
    };
    let ctx: Context = Context::current();
    let h_scene: WeakSceneHandle = ctx.get_scene().downgrade();
    let st_lbl_watch: AgentClientState = state.clone();
    let (drawer_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let now_exp: bool = expanded_groups_sig
                .with(|set: &BTreeSet<String>| set.contains(gid_watch.as_str()))
                .unwrap_or(false);
            let _: bool = group_expanded_sig.set_if_changed(now_exp);
        });
        let h_scene_lbl: WeakSceneHandle = h_scene.clone();
        let _: Effect = Effect::new(move || {
            let all_open: bool = expanded_calls_sig
                .with(|set: &BTreeSet<String>| {
                    !all_ids_watch.is_empty()
                        && all_ids_watch
                            .iter()
                            .all(|cid: &String| set.contains(cid.as_str()))
                })
                .unwrap_or(false);
            let watch_loc: AppLocale = st_lbl_watch.active_locale_untracked();
            let next_lbl: String = if all_open {
                t(watch_loc, I18N_KEY_CHAT_CALL_COLLAPSE_ALL)
            } else {
                t(watch_loc, I18N_KEY_CHAT_CALL_EXPAND_ALL)
            }
            .to_string();
            if expand_all_lbl_sig.set_if_changed(next_lbl.clone())
                && let Some(strong) = h_scene_lbl.upgrade()
            {
                strong.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(exp_all_text_node) {
                            let _: &mut SceneNode = node.set_kind(NodeKind::Text(next_lbl));
                            tree.mark_dirty(exp_all_text_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            }
        });
        Effect::new(move || {
            let is_exp: bool = group_expanded_sig.get();
            let disp: Display = if is_exp { Display::Flex } else { Display::None };
            if let Some(strong) = h_scene.upgrade() {
                strong.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(body_col) {
                            let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                            if layout.get_display() != disp {
                                let _: &mut LayoutStyle = layout.set_display(disp);
                                let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                                tree.mark_dirty(body_col, dirty_all);
                                tree.mark_dirty(card_node, dirty_all);
                            }
                        }
                        tree.mark_dirty(chev_node, DIRTY_PAINT);
                    },
                    (),
                );
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(header_row) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
                let _: &mut SceneNode = node.set_hover_style(Some(header_hover));
            }
            if let Some(node) = tree.get_node_mut(exp_all_btn) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
                let _: &mut SceneNode = node.set_hover_style(Some(exp_btn_hover));
            }
            tree.attach_scope(card_node, drawer_scope);
        },
        (),
    );
    card_node
}

/// Computes the top safe-scroll clearance inside the chat reading lane so messages start directly beneath the floating workspace header without reserving Run Details strip height.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size.
/// - `SafeAreaInsets` - Active hardware safe-area insets.
/// - `PlatformKind` - Active host platform kind.
///
/// # Returns
///
/// - `f32` - Finite top safe-scroll clearance in logical pixels.
#[must_use]
pub(crate) fn compute_chat_top_chrome_pad(
    vp: Size,
    safe: SafeAreaInsets,
    host_platform: PlatformKind,
) -> f32 {
    let vp_mode: WorkspaceViewportMode = AgentClientState::classify_viewport(vp.get_width());
    let (hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry_for_platform(vp, safe, vp_mode, false, host_platform);
    let safe_top: f32 = safe.get_top().max(0.0);
    let visible_hdr: f32 = (hdr_h - safe_top).max(0.0);
    let raw: f32 = visible_hdr + CHAT_TOP_CHROME_GAP_PX;
    let max_reasonable: f32 = if vp.get_height().is_finite() && vp.get_height() > 240.0 {
        (vp.get_height() * 0.25).max(36.0)
    } else {
        80.0
    };
    AgentSafeSync::clamp_f32(raw, 36.0, max_reasonable)
}

/// Computes the bottom safe-scroll clearance for the floating chat composer dock without reserving Run Details strip height.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size.
/// - `SafeAreaInsets` - Active hardware safe-area insets.
/// - `bool` - Whether the chat panel is mounted in compact mobile layout.
///
/// # Returns
///
/// - `f32` - Finite bottom safe-scroll clearance in logical pixels.
#[must_use]
pub(crate) fn compute_chat_symmetric_chrome_pad(
    vp: Size,
    safe: SafeAreaInsets,
    is_compact: bool,
) -> f32 {
    let vp_mode: WorkspaceViewportMode = AgentClientState::classify_viewport(vp.get_width());
    let (hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry(vp, safe, vp_mode, false);
    let safe_bottom: f32 = safe.get_bottom().max(0.0);
    let top_needed: f32 = hdr_h + CHAT_TOP_CHROME_GAP_PX;
    let bottom_needed: f32 = safe_bottom
        + if is_compact {
            CHAT_SYMMETRIC_CHROME_MIN_PAD_PX
        } else {
            CHAT_SYMMETRIC_CHROME_MIN_PAD_PX + 8.0
        };
    let raw: f32 = top_needed.max(bottom_needed);
    let max_reasonable: f32 = if vp.get_height().is_finite() && vp.get_height() > 240.0 {
        (vp.get_height() * 0.42).max(CHAT_SYMMETRIC_CHROME_MIN_PAD_PX)
    } else {
        CHAT_SYMMETRIC_CHROME_MIN_PAD_PX
    };
    AgentSafeSync::clamp_f32(raw, CHAT_SYMMETRIC_CHROME_MIN_PAD_PX, max_reasonable)
}

/// Computes the dynamic bottom scroll-clearance spacer height inside the chat
/// stream so expanded dock accessories (live camera/screen-share preview,
/// pending attachments, and approval gates) never occlude the latest message.
///
/// # Arguments
///
/// - `f32` - Baseline symmetric bottom clearance when only the composer is visible.
/// - `bool` - Whether the live camera or screen-share preview strip is visible.
/// - `bool` - Whether the pending attachment preview strip is visible.
/// - `bool` - Whether a pending tool-approval gate dock is visible.
/// - `f32` - Last measured logical height of `composer_dock` (`0.0` before first layout).
/// - `f32` - Active logical viewport height.
///
/// # Returns
///
/// - `f32` - Clamped bottom safe-spacer height in logical pixels.
#[must_use]
pub(crate) fn compute_chat_bottom_spacer_height(
    base_pad: f32,
    has_vision: bool,
    has_attachments: bool,
    has_approval: bool,
    measured_dock_h: f32,
    vp_h: f32,
) -> f32 {
    let base: f32 = if base_pad.is_finite() {
        base_pad.max(CHAT_SYMMETRIC_CHROME_MIN_PAD_PX)
    } else {
        CHAT_SYMMETRIC_CHROME_MIN_PAD_PX
    };
    let extra_vision: f32 = if has_vision { 58.0 } else { 0.0 };
    let extra_attachments: f32 = if has_attachments { 54.0 } else { 0.0 };
    let extra_approval: f32 = if has_approval { 128.0 } else { 0.0 };
    let estimated_total: f32 = base + extra_vision + extra_attachments + extra_approval;
    let measured_total: f32 = if measured_dock_h.is_finite() && measured_dock_h > 0.0 {
        measured_dock_h + 14.0
    } else {
        0.0
    };
    let raw: f32 = estimated_total.max(measured_total);
    let max_cap: f32 = if vp_h.is_finite() && vp_h > 240.0 {
        (vp_h * 0.68).max(base)
    } else {
        raw.max(base)
    };
    AgentSafeSync::clamp_f32(raw, base, max_cap)
}

/// Locates the mounted `EuvChatComposer` model selector pill button node matching `expected_label`.
///
/// # Arguments
///
/// - `&SceneTree` - Active retained scene tree.
/// - `NodeId` - Mounted composer root node handle.
/// - `&str` - Initial model pill accessibility label.
///
/// # Returns
///
/// - `Option<NodeId>` - Mounted model selector pill `NodeId`, if found.
#[must_use]
fn find_composer_model_pill(
    tree: &SceneTree,
    root: NodeId,
    expected_label: &str,
) -> Option<NodeId> {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid)
            && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                a.get_role() == A11yRole::Button && a.get_label() == expected_label
            })
        {
            return Some(nid);
        }
        for child in tree.children_iter(nid) {
            stack.push(child);
        }
    }
    None
}

/// Finds the first focusable text-input node inside a mounted `EuvChatComposer` subtree.
///
/// # Arguments
///
/// - `&SceneTree` - Retained composer scene.
/// - `NodeId` - Composer subtree root.
///
/// # Returns
///
/// - `Option<NodeId>` - First text field found, or `None`.
#[must_use]
fn find_composer_text_input(tree: &SceneTree, root: NodeId) -> Option<NodeId> {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            let is_text_input: bool = node
                .a11y_props_ref()
                .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::TextInput);
            if is_text_input {
                return Some(nid);
            }
        }
        for child in tree.children_iter(nid) {
            stack.push(child);
        }
    }
    None
}

/// Finds the primary submit button inside a mounted `EuvChatComposer` subtree without matching localized button labels.
///
/// # Arguments
///
/// - `&SceneTree` - Retained composer scene.
/// - `NodeId` - Composer subtree root.
/// - `Option<NodeId>` - Optional model selector pill handle excluded from submit-button matching.
/// - `bool` - Whether the composer is currently streaming (when a stop button precedes any send button).
///
/// # Returns
///
/// - `Option<NodeId>` - Mounted send button `NodeId`, or `None` while only the stop button is rendered.
#[must_use]
fn find_composer_send_button(
    tree: &SceneTree,
    root: NodeId,
    model_pill: Option<NodeId>,
    is_streaming: bool,
) -> Option<NodeId> {
    let mut stack: Vec<NodeId> = vec![root];
    let mut buttons: Vec<NodeId> = Vec::new();
    while let Some(nid) = stack.pop() {
        if Some(nid) != model_pill
            && let Some(node) = tree.get_node(nid)
            && node
                .a11y_props_ref()
                .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Button)
        {
            buttons.push(nid);
        }
        for child in tree.children_iter(nid).rev() {
            stack.push(child);
        }
    }
    if is_streaming {
        if buttons.len() >= 2 {
            buttons.last().copied()
        } else {
            None
        }
    } else {
        buttons.last().copied()
    }
}

/// Paints the crisp upward arrow glyph inside the circular composer Send button using `color`.
///
/// # Arguments
///
/// - `Rect` - Logical canvas bounds of the Send button icon slot.
/// - `&mut DisplayList` - Target frame display list receiving vector line commands.
/// - `Color` - Foreground stroke color matching the active enabled or disabled button surface.
fn draw_composer_send_arrow(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 16.0;
    let sw: f32 = (side * 0.13).clamp(1.5, 2.2);
    dl.push(DrawCommand::Line {
        from: Point::new(ox + 8.0 * u, oy + 12.8 * u),
        to: Point::new(ox + 8.0 * u, oy + 3.6 * u),
        color,
        width: sw,
    });
    dl.push(DrawCommand::Line {
        from: Point::new(ox + 4.0 * u, oy + 7.6 * u),
        to: Point::new(ox + 8.0 * u, oy + 3.4 * u),
        color,
        width: sw,
    });
    dl.push(DrawCommand::Line {
        from: Point::new(ox + 12.0 * u, oy + 7.6 * u),
        to: Point::new(ox + 8.0 * u, oy + 3.4 * u),
        color,
        width: sw,
    });
}

/// Marks every node subtree in `nodes` as reactively theme-owned inside the current scene tree.
///
/// # Arguments
///
/// - `&[NodeId]` - Mounted subtree root node handles.
fn mark_chat_nodes_theme_owned(nodes: &[NodeId]) {
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for &nid in nodes.iter() {
                mark_chat_subtree_theme_owned(tree, nid);
            }
        },
        (),
    );
}

/// Mounts one sleek interactive Starter Action Card inside the Editorial Welcome Stage.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector glyph painted inside the card icon tile.
/// - `&str` - Card headline text.
/// - `&str` - Concise card description text.
/// - `bool` - `true` on compact mobile viewports (stacks 1-column full width).
/// - `&UserPreferences` - Active deep customization preferences.
/// - `ThemeTokens` - Active design tokens.
/// - `F` - Click handler closure executed when the starter card is clicked.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive starter card node handle.
fn mount_starter_action_card<F>(
    glyph: AppIconGlyph,
    title: &str,
    description: &str,
    is_compact: bool,
    prefs: &UserPreferences,
    tokens: ThemeTokens,
    on_click: F,
) -> NodeId
where
    F: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (_, _, card_pad): (f32, f32, f32) = chat_density_metrics(prefs.get_density(), is_compact);
    let card_radius: f32 = chat_card_radius(prefs.get_corner_radius(), geo);
    let scale: f32 = 1.0;
    let card_border: Border = Border::new(geo.get_border_width(), pal.get_border());
    let card_style: Style = if is_compact {
        style! {
            Flex::Grow(FlexFactor::None)
            Flex::Shrink(FlexFactor::None)
            Flex::Basis(Length::Auto)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Auto)
            Height::Min(Length::Auto)
            Flex::AlignSelf(AlignSelf::Stretch)
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Start)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(card_pad))
            Paint::Background(pal.get_card())
            Paint::Border(Border::new(card_border.get_width(), card_border.get_color()))
            Paint::Radius(Length::Number(card_radius))
            Interact::Cursor(CursorIcon::Pointer)
        }
    } else {
        style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(220.0))
            Width::Min(Length::Number(0.0))
            Height::Min(Length::Number(85.0))
            Flex::AlignSelf(AlignSelf::Stretch)
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Start)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(card_pad))
            Paint::Background(pal.get_card())
            Paint::Border(Border::new(card_border.get_width(), card_border.get_color()))
            Paint::Radius(Length::Number(card_radius))
            Interact::Cursor(CursorIcon::Pointer)
        }
    };
    let icon_tile_style: Style = style! {
        Width::Size(Length::Number(32.0))
        Height::Size(Length::Number(32.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let icon_style: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let fg: Color = UiThemeState::live_tokens_untracked(tokens)
            .get_palette()
            .get_primary();
        draw_app_icon_glyph(glyph, bounds, dl, fg);
    };
    let text_col_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let title_style: Style = style! {
        Text::Size(Length::Number((13.5 * scale).max(12.0)))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let desc_style: Style = style! {
        Text::Size(Length::Number((12.0 * scale).max(11.0)))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let title_str: String = title.to_string();
    let a11y_str: String = title_str.clone();
    let desc_str: String = description.to_string();
    let card_node: NodeId = view! {
        row {
            style: card_style
            role: A11yRole::Button
            a11y_label: a11y_str
            on_click: on_click
            row {
                style: icon_tile_style
                canvas {
                    style: icon_style
                    painter: paint_icon
                }
            }
            column {
                style: text_col_style
                text {
                    style: title_style
                    { title_str }
                }
                text {
                    style: desc_style
                    { desc_str }
                }
            }
        }
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(pal.get_accent())
        Paint::Border(Border::new(card_border.get_width(), card_border.get_color()))
        Paint::Radius(Length::Number(card_radius))
    }
    .get_paint();
    attach_chat_hover_paint(card_node, hover_paint);
    card_node
}

/// Mounts the inline Quick-Connect Model Card with 1-click provider preset pills when no custom model profile is active.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&UserPreferences` - Active customization preferences.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Quick-Connect Model Card node handle.
fn mount_quick_connect_card(
    state: &AgentClientState,
    prefs: &UserPreferences,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (_, _, card_pad): (f32, f32, f32) = chat_density_metrics(prefs.get_density(), is_compact);
    let card_radius: f32 = chat_card_radius(prefs.get_corner_radius(), geo);
    let scale: f32 = 1.0;
    let all_presets: Vec<ProviderPresetSpec> = ModelConfigStore::default_provider_presets();
    let wanted_presets: [(&str, &str); 6] = [
        (PRESET_ID_OPENAI, CHAT_PRESET_LBL_OPENAI),
        (PRESET_ID_CODEX, CHAT_PRESET_LBL_CODEX),
        (PRESET_ID_ANTHROPIC, CHAT_PRESET_LBL_ANTHROPIC),
        (PRESET_ID_GEMINI, CHAT_PRESET_LBL_GEMINI),
        (PRESET_ID_OPENROUTER, CHAT_PRESET_LBL_OPENROUTER),
        (PRESET_ID_OLLAMA, CHAT_PRESET_LBL_OLLAMA),
    ];
    let st_cfg: AgentClientState = state.clone();
    let on_cfg = move |_: &Event| {
        st_cfg.open_models_settings();
    };
    let qc_loc: AppLocale = state.active_locale_untracked();
    let configure_btn: NodeId = view! {
        EuvButton {
            label: t(qc_loc, I18N_KEY_CHAT_BTN_CONFIG_MODEL).to_string()
            tokens: tokens
            small()
            on_click: on_cfg
        }
    };
    let mut pill_nodes: Vec<NodeId> = vec![configure_btn];
    for (preset_id, short_label) in wanted_presets.into_iter() {
        if let Some(found) = all_presets
            .iter()
            .find(|p: &&ProviderPresetSpec| p.get_id().as_str() == preset_id)
        {
            let preset_clone: ProviderPresetSpec = found.clone();
            let st_pick: AgentClientState = state.clone();
            let on_preset = move |_: &Event| {
                st_pick.apply_provider_preset(&preset_clone);
                st_pick.open_models_settings();
            };
            let btn: NodeId = view! {
                EuvButton {
                    label: short_label.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_preset
                }
            };
            pill_nodes.push(btn);
        }
    }
    let presets_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let presets_node: NodeId = view! {
        row {
            style: presets_row_style
            ..pill_nodes
        }
    };
    let cpu_icon_style: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_cpu = move |bounds: Rect, dl: &mut DisplayList| {
        let fg: Color = UiThemeState::live_tokens_untracked(tokens)
            .get_palette()
            .get_primary();
        draw_app_icon_glyph(AppIconGlyph::Cpu, bounds, dl, fg);
    };
    let title_style: Style = style! {
        Text::Size(Length::Number((14.0 * scale).max(12.5)))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let sub_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number((12.0 * scale).max(11.0)))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let qc_loc: AppLocale = state.active_locale_untracked();
    let badge_node: NodeId = view! {
        EuvBadge {
            label: t(qc_loc, I18N_KEY_CHAT_QC_BADGE).to_string()
            tone: EuvTone::Primary
            tokens: tokens
        }
    };
    let hdr_left_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(640.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(card_pad))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(card_radius))
    };
    let qc_title: &str = t(qc_loc, I18N_KEY_CHAT_QC_TITLE);
    let qc_sub: &str = t(qc_loc, I18N_KEY_CHAT_QC_SUB);
    view! {
        column {
            style: card_style
            row {
                style: hdr_row_style
                row {
                    style: hdr_left_style
                    canvas {
                        style: cpu_icon_style
                        painter: paint_cpu
                    }
                    text {
                        style: title_style
                        { qc_title }
                    }
                }
                { badge_node }
            }
            text {
                style: sub_style
                { qc_sub }
            }
            { presets_node }
        }
    }
}

/// Mounts the Editorial Welcome Stage displayed when the active thread has no messages yet.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&ModelConfigStore` - Snapshot of configured custom model profiles.
/// - `&[PluginStatusSnapshot]` - Current plugin enablement snapshots.
/// - `&UserPreferences` - Active customization preferences.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted editorial welcome container node handle.
fn mount_editorial_welcome_stage(
    state: &AgentClientState,
    store: &ModelConfigStore,
    snaps: &[PluginStatusSnapshot],
    prefs: &UserPreferences,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let scale: f32 = 1.0;
    let card_radius: f32 = chat_card_radius(prefs.get_corner_radius(), geo);
    let enabled_count: usize = snaps
        .iter()
        .filter(|s: &&PluginStatusSnapshot| s.get_enabled())
        .count();
    let loc: AppLocale = state.active_locale_untracked();
    let ws_name: String = state.workspace_display_name(loc);
    let enabled_count_text: String = enabled_count.to_string();
    let hero_sub_key: &str = if is_compact {
        I18N_KEY_CHAT_STATUS_COMPACT
    } else {
        I18N_KEY_CHAT_STATUS_FULL
    };
    let hero_sub_text: String = t_replace(
        loc,
        hero_sub_key,
        &[
            (I18N_PH_WS, ws_name.as_str()),
            (I18N_PH_COUNT, enabled_count_text.as_str()),
        ],
    );
    let hero_icon_style: Style = style! {
        Width::Size(Length::Number(20.0))
        Height::Size(Length::Number(20.0))
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_hero = move |bounds: Rect, dl: &mut DisplayList| {
        let fg: Color = UiThemeState::live_tokens_untracked(tokens)
            .get_palette()
            .get_primary();
        draw_app_icon_glyph(AppIconGlyph::Sparkles, bounds, dl, fg);
    };
    let hero_tile_px: f32 = if is_compact { 36.0 } else { 42.0 };
    let hero_tile_style: Style = style! {
        Width::Size(Length::Number(hero_tile_px))
        Height::Size(Length::Number(hero_tile_px))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(card_radius))
        Flex::Shrink(FlexFactor::None)
    };
    let headline_style: Style = style! {
        Text::Size(Length::Number((21.0 * scale).max(18.0)))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let sub_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number((12.5 * scale).max(11.5)))
        Text::Color(pal.get_muted_foreground())
        Text::Align(TextAlign::Center)
        Text::Overflow(TextOverflow::Wrap)
    };
    let hero_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let welcome_headline: &str = t(loc, I18N_KEY_CHAT_WELCOME);
    let hero_node: NodeId = view! {
        column {
            style: hero_col_style
            row {
                style: hero_tile_style
                canvas {
                    style: hero_icon_style
                    painter: paint_hero
                }
            }
            text {
                style: headline_style
                { welcome_headline }
            }
            text {
                style: sub_style
                { hero_sub_text }
            }
        }
    };
    let st_diff: AgentClientState = state.clone();
    let card_diff: NodeId = mount_starter_action_card(
        AppIconGlyph::Files,
        t(loc, I18N_KEY_CHAT_STARTER_DIFF_TITLE),
        t(loc, I18N_KEY_CHAT_STARTER_DIFF_DESC),
        is_compact,
        prefs,
        tokens,
        move |_: &Event| {
            st_diff.submit_user_input(CHAT_CMD_DIFF);
        },
    );
    let st_search: AgentClientState = state.clone();
    let card_search: NodeId = mount_starter_action_card(
        AppIconGlyph::Search,
        t(loc, I18N_KEY_CHAT_STARTER_SEARCH_TITLE),
        t(loc, I18N_KEY_CHAT_STARTER_SEARCH_DESC),
        is_compact,
        prefs,
        tokens,
        move |_: &Event| {
            if st_search.is_plugin_enabled(PLUGIN_ID_BUILTIN_DEEPSEARCH) {
                st_search.select_plugin_view(VIEW_ID_DEEPSEARCH);
            } else {
                st_search.submit_user_input(CHAT_CMD_DEEPSEARCH);
            }
        },
    );
    let st_mem: AgentClientState = state.clone();
    let card_memory: NodeId = mount_starter_action_card(
        AppIconGlyph::Memory,
        t(loc, I18N_KEY_CHAT_STARTER_MEMORY_TITLE),
        t(loc, I18N_KEY_CHAT_STARTER_MEMORY_DESC),
        is_compact,
        prefs,
        tokens,
        move |_: &Event| {
            if st_mem.is_plugin_enabled(PLUGIN_ID_BUILTIN_MEMORY) {
                st_mem.select_plugin_view(VIEW_ID_MEMORY);
            } else {
                st_mem.submit_user_input(CHAT_CMD_MEMORY);
            }
        },
    );
    let st_plug: AgentClientState = state.clone();
    let card_plugins: NodeId = mount_starter_action_card(
        AppIconGlyph::Plugins,
        t(loc, I18N_KEY_CHAT_STARTER_PLUGINS_TITLE),
        t(loc, I18N_KEY_CHAT_STARTER_PLUGINS_DESC),
        is_compact,
        prefs,
        tokens,
        move |_: &Event| {
            st_plug.select_plugin_view(VIEW_ID_CORE_PLUGINS);
        },
    );
    let cards_grid_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(640.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let starters_grid: NodeId = if is_compact {
        view! {
            column {
                style: cards_grid_style
                { card_diff }
                { card_search }
                { card_memory }
                { card_plugins }
            }
        }
    } else {
        let pair_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let pair_row_style_two: Style = pair_row_style;
        view! {
            column {
                style: cards_grid_style
                row {
                    style: pair_row_style
                    { card_diff }
                    { card_search }
                }
                row {
                    style: pair_row_style_two
                    { card_memory }
                    { card_plugins }
                }
            }
        }
    };
    let wrap_h_pad: f32 = if is_compact { 12.0 } else { SPACE_MD };
    let wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(if is_compact { SPACE_SM } else { SPACE_MD }))
        Space::Padding(Edges::new(
            if is_compact { 4.0 } else { SPACE_XS },
            wrap_h_pad,
            if is_compact { SPACE_SM } else { SPACE_MD },
            wrap_h_pad,
        ))
        Flex::Shrink(FlexFactor::None)
    };
    let stage: NodeId = view! {
        column {
            style: wrap_style
            { hero_node }
        }
    };
    let quick_connect_opt: Option<NodeId> = if store.active_profile().is_none() {
        Some(mount_quick_connect_card(state, prefs, is_compact, tokens))
    } else {
        None
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(qc_node) = quick_connect_opt {
                tree.append_child(stage, qc_node);
            }
            tree.append_child(stage, starters_grid);
        },
        (),
    );
    stage
}

/// Resolves `(idle_bg, fg, border, hover_bg)` theme colors for a [`ComposerChipTone`].
///
/// # Arguments
///
/// - `ComposerChipTone` - Visual emphasis tone for idle, active, warning, or queue states.
/// - `ThemePalette` - Active theme color palette.
///
/// # Returns
///
/// - `(Color, Color, Color, Color)` - Tuple of `(idle_bg, foreground, border, hover_bg)`.
#[must_use]
fn resolve_composer_chip_colors(
    tone: ComposerChipTone,
    pal: ThemePalette,
) -> (Color, Color, Color, Color) {
    match tone {
        ComposerChipTone::Neutral => (
            pal.get_card(),
            pal.get_foreground(),
            pal.get_border(),
            pal.get_muted(),
        ),
        ComposerChipTone::PrimaryActive => {
            let active_bg: Color = pal.get_primary();
            let active_fg: Color =
                pal.readable_foreground_with(pal.get_primary_foreground(), active_bg);
            let active_hover: Color =
                ThemeTokens::blend_over(pal.get_foreground().with_alpha(24), active_bg);
            (active_bg, active_fg, active_bg, active_hover)
        }
        ComposerChipTone::WarningActive => {
            let bg: Color =
                ThemeTokens::blend_over(pal.get_warning().with_alpha(32), pal.get_card());
            let fg: Color = pal.readable_foreground_with(pal.get_foreground(), bg);
            let hover: Color =
                ThemeTokens::blend_over(pal.get_warning().with_alpha(52), pal.get_card());
            (bg, fg, pal.get_warning().with_alpha(140), hover)
        }
        ComposerChipTone::AccentQueue => {
            let bg: Color =
                ThemeTokens::blend_over(pal.get_primary().with_alpha(28), pal.get_card());
            let fg: Color = pal.readable_foreground_with(pal.get_primary(), bg);
            let hover: Color =
                ThemeTokens::blend_over(pal.get_primary().with_alpha(48), pal.get_card());
            (bg, fg, pal.get_primary().with_alpha(120), hover)
        }
    }
}

/// Mounts a permanent stable circular icon-only composer toolbar button (`44x44px` on mobile, `28x28px` on desktop) with reactive tone, `OutlineSurface` hover/press feedback, and keyboard focusability.
///
/// # Arguments
///
/// - `&'static str` - Vector icon lookup key painted centered inside the circular button.
/// - `&str` - Accessibility button label describing the action.
/// - `bool` - `true` on compact mobile viewports to enforce `>= 44px` touch target dimensions.
/// - `ToneFn` - Reactive closure resolving the active [`ComposerChipTone`] without remounting the node.
/// - `ThemeTokens` - Active design tokens.
/// - `ClickFn` - Click event callback.
///
/// # Returns
///
/// - `NodeId` - Mounted permanent circular icon button handle.
#[must_use]
fn mount_permanent_composer_icon_btn<ToneFn, ClickFn>(
    icon_key: &'static str,
    a11y_label: &str,
    is_compact: bool,
    tone_fn: ToneFn,
    tokens: ThemeTokens,
    on_click_fn: ClickFn,
) -> NodeId
where
    ToneFn: Fn() -> ComposerChipTone + 'static,
    ClickFn: Fn(&Event) + 'static,
{
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let init_pal: ThemePalette = init_tok.get_palette();
    let init_geo: ThemeGeometry = init_tok.get_geometry();
    let init_tone: ComposerChipTone = ComposerChipTone::Neutral;
    let (bg_color, _, border_color, _): (Color, Color, Color, Color) =
        resolve_composer_chip_colors(init_tone, init_pal);
    let tone_sig: Signal<ComposerChipTone> = Signal::new(init_tone);
    let btn_edge: f32 = if is_compact {
        CHAT_TOOLBAR_TOUCH_TARGET_MOBILE_PX
    } else {
        CHAT_TOOLBAR_CHIP_HEIGHT_PX
    };
    let icon_edge: f32 = if is_compact {
        CHAT_TOOLBAR_ICON_MOBILE_PX
    } else {
        CHAT_TOOLBAR_ICON_ONLY_PX
    };
    let icon_style: Style = style! {
        Width::Size(Length::Number(icon_edge))
        Height::Size(Length::Number(icon_edge))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let (_, fg, _, _): (Color, Color, Color, Color) =
            resolve_composer_chip_colors(tone_sig.get_untracked(), cur_pal);
        draw_exquisite_icon_by_key(icon_key, bounds, dl, fg);
    };
    let btn_style: Style = style! {
        Width::Size(Length::Number(btn_edge))
        Height::Size(Length::Number(btn_edge))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Background(bg_color)
        Paint::Border(Border::new(init_geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let a11y_owned: String = a11y_label.to_string();
    let mut icon_node: NodeId = NodeId::default();
    let btn_node: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click_fn
            canvas {
                node_ref: icon_node
                style: icon_style
                painter: paint_icon
            }
        }
    };
    let hov_sig: Signal<bool> = Signal::new(false);
    let press_sig: Signal<bool> = Signal::new(false);
    let mut ctx: Context = Context::current();
    ctx.on_pointer_enter(btn_node, move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(true);
    });
    ctx.on_pointer_leave(btn_node, move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(false);
        let _: bool = press_sig.set_if_changed(false);
    });
    ctx.on_pointer_down(btn_node, move |_: &Event| {
        let _: bool = press_sig.set_if_changed(true);
    });
    ctx.on_pointer_up(btn_node, move |_: &Event| {
        let _: bool = press_sig.set_if_changed(false);
    });
    ctx.on_pointer_cancel(btn_node, move |_: &Event| {
        let _: bool = press_sig.set_if_changed(false);
    });
    let h_scene: SceneHandle = ctx.get_scene().clone();
    let (btn_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let next_tone: ComposerChipTone = tone_fn();
            let _: bool = tone_sig.set_if_changed(next_tone);
            let is_hov: bool = hov_sig.get();
            let is_press: bool = press_sig.get();
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let (idle_bg, _, next_border, next_hover_bg): (Color, Color, Color, Color) =
                resolve_composer_chip_colors(next_tone, lp);
            let eff_bg: Color = if is_press {
                lp.interaction_colors(InteractionRole::OutlineSurface, false, is_hov, true)
                    .get_bg()
            } else if is_hov {
                next_hover_bg
            } else {
                idle_bg
            };
            let next_hover: PaintStyle = style! {
                Paint::Background(next_hover_bg)
                Paint::Border(Border::new(lg.get_border_width(), next_border))
                Paint::Radius(Length::Number(RADIUS_PILL))
            }
            .get_paint();
            h_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(eff_bg))
                            .set_border(Border::new(lg.get_border_width(), next_border));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                        tree.mark_dirty(btn_node, DIRTY_PAINT);
                    }
                    tree.mark_dirty(icon_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn_node) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            mark_chat_subtree_theme_owned(tree, btn_node);
            tree.attach_scope(btn_node, btn_scope);
        },
        (),
    );
    btn_node
}

/// Mounts a dismissible composer toolbar pill chip with a crisp leading icon and trailing `ICON_KEY_CLOSE` vector icon (zero Unicode `×` glyph fallback).
///
/// # Arguments
///
/// - `&'static str` - Leading vector icon lookup key.
/// - `&str` - Visible chip label text.
/// - `&str` - Accessible button label.
/// - `ComposerChipTone` - Theme-driven surface tone.
/// - `ThemeTokens` - Active design tokens.
/// - `ClickFn` - Click callback dismissing/removing the chip.
///
/// # Returns
///
/// - `NodeId` - Mounted dismissible chip handle.
#[must_use]
fn mount_dismissible_composer_chip<ClickFn>(
    icon_key: &'static str,
    label: &str,
    a11y_label: &str,
    tone: ComposerChipTone,
    tokens: ThemeTokens,
    on_click_fn: ClickFn,
) -> NodeId
where
    ClickFn: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (bg_color, fg_color, border_color, hover_bg): (Color, Color, Color, Color) =
        resolve_composer_chip_colors(tone, pal);
    let icon_style: Style = style! {
        Width::Size(Length::Number(CHAT_TOOLBAR_CHIP_ICON_PX))
        Height::Size(Length::Number(CHAT_TOOLBAR_CHIP_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let close_style: Style = style! {
        Width::Size(Length::Number(12.0))
        Height::Size(Length::Number(12.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_lead = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let (_, fg, _, _): (Color, Color, Color, Color) =
            resolve_composer_chip_colors(tone, cur_pal);
        draw_exquisite_icon_by_key(icon_key, bounds, dl, fg);
    };
    let paint_close = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let (_, fg, _, _): (Color, Color, Color, Color) =
            resolve_composer_chip_colors(tone, cur_pal);
        draw_exquisite_icon_by_key(ICON_KEY_CLOSE, bounds, dl, fg);
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(CHAT_TOOLBAR_CHIP_FONT_PX))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg_color)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let chip_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(CHAT_TOOLBAR_CHIP_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(CHAT_TOOLBAR_CHIP_GAP_PX))
        Space::Padding(Edges::new(0.0, CHAT_TOOLBAR_CHIP_PAD_X_PX, 0.0, CHAT_TOOLBAR_CHIP_PAD_X_PX))
        Paint::Background(bg_color)
        Paint::Border(Border::new(geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let label_owned: String = label.to_string();
    let a11y_owned: String = a11y_label.to_string();
    let chip_node: NodeId = view! {
        row {
            style: chip_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click_fn
            canvas {
                style: icon_style
                painter: paint_lead
            }
            text {
                style: lbl_style
                { label_owned }
            }
            canvas {
                style: close_style
                painter: paint_close
            }
        }
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    attach_chat_hover_paint(chip_node, hover_paint);
    chip_node
}

/// Mounts a compact 24px pill action button inside a live vision preview card (`Flip`, `Snap`, or `Stop`).
///
/// # Arguments
///
/// - `&'static str` - Crisp 24x24 vector icon key.
/// - `&str` - Localized visible button label.
/// - `&str` - Accessibility description.
/// - `ComposerChipTone` - Theme-driven surface tone.
/// - `bool` - When `true`, expands equally with sibling buttons inside a horizontal strip.
/// - `ThemeTokens` - Active live design tokens.
/// - `ClickFn` - Click event callback.
///
/// # Returns
///
/// - `NodeId` - Mounted compact action button handle.
#[must_use]
fn mount_vision_card_action_btn<ClickFn>(
    icon_key: &'static str,
    label: &str,
    a11y_label: &str,
    tone: ComposerChipTone,
    expand_equal: bool,
    tokens: ThemeTokens,
    on_click_fn: ClickFn,
) -> NodeId
where
    ClickFn: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (bg_color, fg_color, border_color, hover_bg): (Color, Color, Color, Color) =
        resolve_composer_chip_colors(tone, pal);
    let icon_style: Style = style! {
        Width::Size(Length::Number(12.0))
        Height::Size(Length::Number(12.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let (_, fg, _, _): (Color, Color, Color, Color) =
            resolve_composer_chip_colors(tone, cur_pal);
        draw_exquisite_icon_by_key(icon_key, bounds, dl, fg);
    };
    let text_style: Style = style! {
        Text::Size(Length::Number(11.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg_color)
        Text::Overflow(TextOverflow::Ellipsis)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let btn_rad: f32 = geo.get_radius_md();
    let btn_style: Style = style! {
        if expand_equal { Flex::Grow(FlexFactor::One) } else { Flex::Grow(FlexFactor::None) }
        if expand_equal { Flex::Shrink(FlexFactor::One) } else { Flex::Shrink(FlexFactor::None) }
        if expand_equal { Flex::Basis(Length::Number(0.0)) } else { Flex::Basis(Length::Auto) }
        if expand_equal { Width::Size(Length::Auto) } else { Width::Size(Length::FitContent) }
        Width::Min(Length::Number(48.0))
        Height::Size(Length::Number(CHAT_VISION_ACTION_H_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(0.0, 10.0, 0.0, 9.0))
        Paint::Background(bg_color)
        Paint::Border(Border::new(geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(btn_rad))
        Layout::Overflow(Overflow::Hidden)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let label_owned: String = label.to_string();
    let a11y_owned: String = a11y_label.to_string();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click_fn
            canvas {
                style: icon_style
                painter: paint_icon
            }
            text {
                style: text_style
                { label_owned }
            }
        }
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(btn_rad))
    }
    .get_paint();
    attach_chat_hover_paint(btn, hover_paint);
    btn
}

/// Formats the live vision preview header badge text for `source` and `facing`.
///
/// # Arguments
///
/// - `VisionCaptureSource` - Visual capture source (`Camera` or `Screen`).
/// - `AppLocale` - Active UI locale.
/// - `CameraFacing` - Active camera lens orientation.
///
/// # Returns
///
/// - `String` - Localized live preview badge label.
#[must_use]
fn format_vision_card_badge_text(
    source: VisionCaptureSource,
    cur_loc: AppLocale,
    cur_facing: CameraFacing,
) -> String {
    match source {
        VisionCaptureSource::Camera => {
            let facing_lbl: &str = match cur_facing {
                CameraFacing::Front => t(cur_loc, I18N_KEY_VISION_FRONT),
                CameraFacing::Back => t(cur_loc, I18N_KEY_VISION_BACK),
            };
            format!("{} · {facing_lbl}", t(cur_loc, I18N_KEY_VISION_CAMERA))
        }
        VisionCaptureSource::Screen => t(cur_loc, I18N_KEY_VISION_SCREEN_SHARE).to_string(),
    }
}

/// Formats the live vision preview metadata text showing resolution, capturing status, or live hint.
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `Option<&LiveVisionFrame>` - Most recent captured frame when available.
/// - `bool` - Whether a capture refresh is currently in flight.
///
/// # Returns
///
/// - `String` - Compact resolution or status string for the preview card header.
#[must_use]
fn format_vision_card_meta_text(
    cur_loc: AppLocale,
    frame_now: Option<&LiveVisionFrame>,
    busy_now: bool,
) -> String {
    if let Some(f) = frame_now
        && f.get_width() > 0
        && f.get_height() > 0
    {
        format!("{}×{}", f.get_width(), f.get_height())
    } else if busy_now {
        t(cur_loc, I18N_KEY_VISION_CAPTURING).to_string()
    } else {
        t(cur_loc, I18N_KEY_VISION_LIVE_HINT).to_string()
    }
}

/// Mounts a sleek compact Live Vision Preview card on permanent stable `NodeId`s, updating thumbnail pixels, facing badge, and capture metadata via fine-grained reactive bindings so Flip/Snap/Stop clicks never drop across capture ticks.
///
/// # Arguments
///
/// - `VisionCaptureSource` - Capture source represented by this card (`Camera` or `Screen`).
/// - `bool` - Compact mobile viewport mode flag.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted compact live vision preview card handle.
#[must_use]
fn mount_live_vision_preview_card(
    source: VisionCaptureSource,
    is_compact: bool,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let loc: AppLocale = state.active_locale_untracked();
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let facing_sig: Signal<CameraFacing> = state.get_camera_facing();
    let frame_sig: Signal<Option<LiveVisionFrame>> = match source {
        VisionCaptureSource::Camera => state.get_live_camera_frame(),
        VisionCaptureSource::Screen => state.get_live_screen_frame(),
    };
    let busy_sig: Signal<bool> = state.get_vision_capture_busy();
    let thumb_w: f32 = if is_compact {
        CHAT_VISION_THUMB_W_COMPACT_PX
    } else {
        CHAT_VISION_THUMB_W_PX
    };
    let thumb_h: f32 = if is_compact {
        CHAT_VISION_THUMB_H_COMPACT_PX
    } else {
        CHAT_VISION_THUMB_H_PX
    };
    let placeholder_icon_key: &'static str = match source {
        VisionCaptureSource::Camera => ICON_KEY_CAMERA,
        VisionCaptureSource::Screen => ICON_KEY_SCREEN_SHARE,
    };
    let thumb_style: Style = style! {
        Width::Size(Length::Number(thumb_w))
        Height::Size(Length::Number(thumb_h))
        Paint::Radius(Length::Number(CHAT_VISION_THUMB_RADIUS_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let initial_badge_text: String =
        format_vision_card_badge_text(source, loc, facing_sig.get_untracked());
    let initial_frame: Option<LiveVisionFrame> = frame_sig.get_untracked();
    let initial_meta_text: String =
        format_vision_card_meta_text(loc, initial_frame.as_ref(), busy_sig.get_untracked());
    let dot_style: Style = style! {
        Width::Size(Length::Number(CHAT_VISION_DOT_PX))
        Height::Size(Length::Number(CHAT_VISION_DOT_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let badge_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let meta_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Clip)
        Flex::Shrink(FlexFactor::None)
    };
    let header_row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
    };
    let actions_row_style: Style = style! {
        if is_compact { Width::Size(Length::Percent(100.0)) } else { Width::Size(Length::FitContent) }
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Wrap(FlexWrap::Wrap)
        Space::Gap(Length::Number(SPACE_XS))
        if is_compact { Flex::Shrink(FlexFactor::One) } else { Flex::Shrink(FlexFactor::None) }
        Width::Min(Length::Number(0.0))
    };
    let actions_row: NodeId = view! {
        row {
            style: actions_row_style
        }
    };
    let mut action_btns: Vec<NodeId> = Vec::with_capacity(3);
    if source == VisionCaptureSource::Camera {
        let st_flip: AgentClientState = state.clone();
        action_btns.push(mount_vision_card_action_btn(
            ICON_KEY_FLIP_CAMERA,
            t(loc, I18N_KEY_VISION_FLIP),
            t(loc, I18N_KEY_CHAT_A11Y_VISION_FLIP),
            ComposerChipTone::Neutral,
            is_compact,
            tokens,
            move |_: &Event| {
                let _: CameraFacing = st_flip.flip_camera();
            },
        ));
    }
    let st_snap: AgentClientState = state.clone();
    action_btns.push(mount_vision_card_action_btn(
        ICON_KEY_PLUS,
        t(loc, I18N_KEY_VISION_SNAP),
        t(loc, I18N_KEY_CHAT_A11Y_VISION_SNAP),
        ComposerChipTone::PrimaryActive,
        is_compact,
        tokens,
        move |_: &Event| {
            let _: bool = st_snap.snap_live_vision_frame_to_attachments(source);
        },
    ));
    let st_stop: AgentClientState = state.clone();
    action_btns.push(mount_vision_card_action_btn(
        ICON_KEY_CLOSE,
        t(loc, I18N_KEY_VISION_STOP),
        t(loc, I18N_KEY_CHAT_A11Y_VISION_STOP),
        ComposerChipTone::WarningActive,
        is_compact,
        tokens,
        move |_: &Event| match source {
            VisionCaptureSource::Camera => {
                let _: bool = st_stop.toggle_camera();
            }
            VisionCaptureSource::Screen => {
                let _: bool = st_stop.toggle_screen_share();
            }
        },
    ));
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for btn in action_btns {
                tree.append_child(actions_row, btn);
            }
        },
        (),
    );
    let info_col_style: Style = style! {
        if is_compact { Flex::Direction(FlexDirection::Column) } else { Flex::Direction(FlexDirection::Row) }
        if is_compact { Flex::AlignItems(AlignItems::Stretch) } else { Flex::AlignItems(AlignItems::Center) }
        if is_compact { Flex::JustifyContent(JustifyContent::Center) } else { Flex::JustifyContent(JustifyContent::SpaceBetween) }
        Space::Gap(Length::Number(if is_compact { 5.0 } else { SPACE_SM }))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let card_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::AlignSelf(AlignSelf::Stretch)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(5.0, 8.0, 5.0, 6.0))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let thumb_node: NodeId = view! {
        canvas {
            style: thumb_style
            painter: move |bounds: Rect, dl: &mut DisplayList| {
                dl.push(DrawCommand::PushClip(bounds));
                let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
                let radius: CornerRadius = CornerRadius::all(CHAT_VISION_THUMB_RADIUS_PX);
                dl.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: cur_pal.get_muted(),
                    radius,
                    border: Border::new(1.0, cur_pal.get_border()),
                });
                let preview_pixels: Option<(u32, u32, Arc<Vec<u8>>)> = frame_sig
                .get_untracked()
                .filter(|f: &LiveVisionFrame| f.has_rgba_preview())
                .map(|f: LiveVisionFrame| {
                    (
                        f.get_preview_width(),
                        f.get_preview_height(),
                        Arc::new(f.get_rgba_preview().clone()),
                    )
                });
                if let Some((pw, ph, pixels)) = preview_pixels {
                    dl.push(DrawCommand::SharedImage {
                        rect: bounds,
                        opacity: 1.0,
                        width: pw,
                        height: ph,
                        pixels,
                        radius,
                    });
                } else {
                    let side: f32 = CHAT_VISION_PLACEHOLDER_ICON_PX;
                    let icon_rect: Rect = Rect::new(
                        bounds.get_x() + (bounds.get_width() - side) * 0.5,
                        bounds.get_y() + (bounds.get_height() - side) * 0.5,
                        side,
                        side,
                    );
                    draw_exquisite_icon_by_key(
                        placeholder_icon_key,
                        icon_rect,
                        dl,
                        cur_pal.get_muted_foreground(),
                    );
                }
                dl.push(DrawCommand::PopClip);
            }
        }
    };
    let badge_node: NodeId = view! {
        text {
            style: badge_style
            { initial_badge_text }
        }
    };
    let meta_node: NodeId = view! {
        text {
            style: meta_style
            { initial_meta_text }
        }
    };
    let card_node: NodeId = view! {
        row {
            style: card_style
            { thumb_node }
            view {
                style: info_col_style
                row {
                    style: header_row_style
                    canvas {
                        style: dot_style
                        painter: move |bounds: Rect, dl: &mut DisplayList| {
                            let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
                            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
                            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
                            dl.push(DrawCommand::Circle {
                                center: Point::new(cx, cy),
                                radius: 3.0,
                                color: cur_pal.get_primary(),
                            });
                        }
                    }
                    { badge_node }
                    { meta_node }
                }
                { actions_row }
            }
        }
    };
    let ctx_thumb: Context = ctx.clone();
    let _: Effect = Effect::new(move || {
        let _: Option<LiveVisionFrame> = frame_sig.get();
        ctx_thumb.get_scene().with_write(
            |tree: &mut SceneTree| {
                if tree.get_node(thumb_node).is_some() {
                    tree.mark_dirty(thumb_node, DIRTY_PAINT);
                }
            },
            (),
        );
    });
    let ctx_badge: Context = ctx.clone();
    let _: Effect = Effect::new(move || {
        let cur_loc: AppLocale = locale_sig.get();
        let cur_facing: CameraFacing = facing_sig.get();
        let next_txt: String = format_vision_card_badge_text(source, cur_loc, cur_facing);
        ctx_badge.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(badge_node)
                    && let NodeKind::Text(ref mut current_txt) = *node.get_mut_kind()
                    && *current_txt != next_txt
                {
                    *current_txt = next_txt.clone();
                    tree.mark_dirty(badge_node, DIRTY_LAYOUT | DIRTY_PAINT);
                }
            },
            (),
        );
    });
    let ctx_meta: Context = ctx.clone();
    let _: Effect = Effect::new(move || {
        let cur_loc: AppLocale = locale_sig.get();
        let frame_now: Option<LiveVisionFrame> = frame_sig.get();
        let busy_now: bool = busy_sig.get();
        let next_txt: String = format_vision_card_meta_text(cur_loc, frame_now.as_ref(), busy_now);
        ctx_meta.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(meta_node)
                    && let NodeKind::Text(ref mut current_txt) = *node.get_mut_kind()
                    && *current_txt != next_txt
                {
                    *current_txt = next_txt.clone();
                    tree.mark_dirty(meta_node, DIRTY_LAYOUT | DIRTY_PAINT);
                }
            },
            (),
        );
    });
    card_node
}

/// Mounts a permanent, non-rebuilding Hold-to-Talk microphone button (`44x44px` on mobile, `28x28px` on desktop) enforcing a strict `180ms` hold threshold with scroll and event propagation locks.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state handling `start_voice_recording` and `stop_voice_recording`.
/// - `ThemeTokens` - Active live design tokens.
/// - `bool` - `true` on compact mobile viewports to enforce `>= 44px` touch target dimensions.
/// - `Signal<bool>` - Reactive recording-active signal.
/// - `Signal<bool>` - Reactive background-transcription busy signal.
///
/// # Returns
///
/// - `NodeId` - Mounted permanent Hold-to-Talk microphone button node handle.
#[must_use]
fn mount_push_to_talk_mic_btn(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
    voice_recording_sig: Signal<bool>,
    voice_busy_sig: Signal<bool>,
) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let init_pal: ThemePalette = init_tok.get_palette();
    let init_geo: ThemeGeometry = init_tok.get_geometry();
    let init_tone: ComposerChipTone = if voice_recording_sig.get_untracked() {
        ComposerChipTone::PrimaryActive
    } else if voice_busy_sig.get_untracked() {
        ComposerChipTone::WarningActive
    } else {
        ComposerChipTone::Neutral
    };
    let (bg_color, _, border_color, hover_bg): (Color, Color, Color, Color) =
        resolve_composer_chip_colors(init_tone, init_pal);
    let press_sig: Signal<bool> = Signal::new(false);
    let hov_sig: Signal<bool> = Signal::new(false);
    let btn_edge: f32 = if is_compact {
        CHAT_TOOLBAR_TOUCH_TARGET_MOBILE_PX
    } else {
        CHAT_TOOLBAR_CHIP_HEIGHT_PX
    };
    let icon_edge: f32 = if is_compact {
        CHAT_TOOLBAR_ICON_MOBILE_PX
    } else {
        CHAT_TOOLBAR_ICON_ONLY_PX
    };
    let icon_style: Style = style! {
        Width::Size(Length::Number(icon_edge))
        Height::Size(Length::Number(icon_edge))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let cur_tone: ComposerChipTone = if voice_recording_sig.get_untracked() {
            ComposerChipTone::PrimaryActive
        } else if voice_busy_sig.get_untracked() || press_sig.get_untracked() {
            ComposerChipTone::WarningActive
        } else {
            ComposerChipTone::Neutral
        };
        let (_, fg, _, _): (Color, Color, Color, Color) =
            resolve_composer_chip_colors(cur_tone, cur_pal);
        draw_exquisite_icon_by_key(ICON_KEY_VOICE, bounds, dl, fg);
    };
    let btn_style: Style = style! {
        Width::Size(Length::Number(btn_edge))
        Height::Size(Length::Number(btn_edge))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Background(bg_color)
        Paint::Border(Border::new(init_geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let mut icon_node: NodeId = NodeId::default();
    let mic_loc: AppLocale = state.active_locale_untracked();
    let btn_node: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: t(mic_loc, I18N_KEY_CHAT_A11Y_VOICE_MIC).to_string()
            canvas {
                node_ref: icon_node
                style: icon_style
                painter: paint_icon
            }
        }
    };
    let init_hover: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(init_geo.get_border_width(), border_color))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    attach_chat_hover_paint(btn_node, init_hover);
    let mut ctx: Context = Context::current();
    let hold_gen: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let hold_timer_id: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let hold_started_recording: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let was_recording_on_down: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let hold_down_ms: Rc<Cell<Option<u64>>> = Rc::new(Cell::new(None));
    ctx.on_pointer_enter(btn_node, move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(true);
    });
    ctx.on_pointer_leave(btn_node, move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(false);
    });
    let st_down: AgentClientState = state.clone();
    let ctx_down: Context = ctx.clone();
    let gen_down: Rc<Cell<u64>> = Rc::clone(&hold_gen);
    let timer_down: Rc<Cell<u64>> = Rc::clone(&hold_timer_id);
    let rec_down: Rc<Cell<bool>> = Rc::clone(&hold_started_recording);
    let was_rec_down: Rc<Cell<bool>> = Rc::clone(&was_recording_on_down);
    let ms_down: Rc<Cell<Option<u64>>> = Rc::clone(&hold_down_ms);
    ctx.on_pointer_down(btn_node, move |_: &Event| {
        let prev_tid: u64 = timer_down.replace(0);
        ctx_down.cancel_timeout(prev_tid);
        let next_gen: u64 = gen_down.get().wrapping_add(1);
        gen_down.set(next_gen);
        rec_down.set(false);
        let already_rec: bool = voice_recording_sig.get_untracked();
        was_rec_down.set(already_rec);
        ms_down.set(Some(ctx_down.elapsed_ms()));
        let _: bool = press_sig.set_if_changed(true);
        if already_rec {
            return;
        }
        let st_arm: AgentClientState = st_down.clone();
        let gen_arm: Rc<Cell<u64>> = Rc::clone(&gen_down);
        let rec_arm: Rc<Cell<bool>> = Rc::clone(&rec_down);
        let tid: u64 = ctx_down.schedule_timeout(PTT_HOLD_ARM_THRESHOLD_MS, move || {
            if gen_arm.get() == next_gen && press_sig.get_untracked() {
                rec_arm.set(true);
                st_arm.start_voice_recording();
            }
        });
        timer_down.set(tid);
    });
    ctx.on_pointer_move(btn_node, |_: &Event| {});
    let st_up: AgentClientState = state.clone();
    let ctx_up: Context = ctx.clone();
    let gen_up: Rc<Cell<u64>> = Rc::clone(&hold_gen);
    let timer_up: Rc<Cell<u64>> = Rc::clone(&hold_timer_id);
    let rec_up: Rc<Cell<bool>> = Rc::clone(&hold_started_recording);
    let was_rec_up: Rc<Cell<bool>> = Rc::clone(&was_recording_on_down);
    let ms_up: Rc<Cell<Option<u64>>> = Rc::clone(&hold_down_ms);
    ctx.on_pointer_up(btn_node, move |_: &Event| {
        let was_pressed: bool = press_sig.get_untracked();
        let _: bool = press_sig.set_if_changed(false);
        let prev_tid: u64 = timer_up.replace(0);
        ctx_up.cancel_timeout(prev_tid);
        gen_up.set(gen_up.get().wrapping_add(1));
        let started_rec: bool = rec_up.replace(false);
        let had_rec: bool = was_rec_up.replace(false);
        let down_at: Option<u64> = ms_up.replace(None);
        let is_active_rec: bool = voice_recording_sig.get_untracked();
        if (had_rec || started_rec) || is_active_rec {
            st_up.stop_voice_recording();
        } else if was_pressed {
            let held_ms: u64 = down_at
                .map(|t0: u64| ctx_up.elapsed_ms().saturating_sub(t0))
                .unwrap_or(0);
            if held_ms < PTT_HOLD_ARM_THRESHOLD_MS {
                let loc: AppLocale = st_up.active_locale_untracked();
                st_up.update_voice_notice(t(loc, I18N_KEY_VOICE_HOLD_TO_SPEAK).to_string(), false);
            }
        }
    });
    let st_cancel: AgentClientState = state.clone();
    let ctx_cancel: Context = ctx.clone();
    let gen_cancel: Rc<Cell<u64>> = Rc::clone(&hold_gen);
    let timer_cancel: Rc<Cell<u64>> = Rc::clone(&hold_timer_id);
    let rec_cancel: Rc<Cell<bool>> = Rc::clone(&hold_started_recording);
    let was_rec_cancel: Rc<Cell<bool>> = Rc::clone(&was_recording_on_down);
    let ms_cancel: Rc<Cell<Option<u64>>> = Rc::clone(&hold_down_ms);
    ctx.on_pointer_cancel(btn_node, move |_: &Event| {
        let _: bool = press_sig.set_if_changed(false);
        let prev_tid: u64 = timer_cancel.replace(0);
        ctx_cancel.cancel_timeout(prev_tid);
        gen_cancel.set(gen_cancel.get().wrapping_add(1));
        was_rec_cancel.set(false);
        ms_cancel.set(None);
        if rec_cancel.replace(false) || voice_recording_sig.get_untracked() {
            st_cancel.stop_voice_recording();
        }
    });
    let h_scene: SceneHandle = ctx.get_scene().clone();
    let (mic_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let is_rec: bool = voice_recording_sig.get();
            let is_busy: bool = voice_busy_sig.get();
            let is_press: bool = press_sig.get();
            let is_hov: bool = hov_sig.get();
            let next_tone: ComposerChipTone = if is_rec {
                ComposerChipTone::PrimaryActive
            } else if is_busy || is_press {
                ComposerChipTone::WarningActive
            } else {
                ComposerChipTone::Neutral
            };
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let (next_bg, _, next_border, next_hover_bg): (Color, Color, Color, Color) =
                resolve_composer_chip_colors(next_tone, lp);
            let eff_bg: Color = if is_hov && !is_rec && !is_press {
                next_hover_bg
            } else {
                next_bg
            };
            let next_hover: PaintStyle = style! {
                Paint::Background(next_hover_bg)
                Paint::Border(Border::new(lg.get_border_width(), next_border))
                Paint::Radius(Length::Number(RADIUS_PILL))
            }
            .get_paint();
            h_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn_node) {
                        let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
                        let _: &mut PaintStyle = paint
                            .set_background(Some(eff_bg))
                            .set_border(Border::new(lg.get_border_width(), next_border));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                        let _: &mut InteractionState =
                            node.get_mut_interaction().set_focusable(true);
                        tree.mark_dirty(btn_node, DIRTY_PAINT);
                    }
                    tree.mark_dirty(icon_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(btn_node, mic_scope);
        },
        (),
    );
    btn_node
}

/// Resolves the concise composer toolbar voice status text from live recording, transcription busy, and notice signals.
///
/// # Arguments
///
/// - `bool` - `true` while microphone dictation is actively recording.
/// - `bool` - `true` while background STT transcription or voice work is busy.
/// - `&str` - Raw transient notice string.
/// - `AppLocale` - Active UI locale for localized recording and transcribing captions.
///
/// # Returns
///
/// - `String` - Single-line toolbar notice caption (empty when hidden).
#[must_use]
fn resolve_composer_voice_notice_text(
    is_rec: bool,
    is_busy: bool,
    raw: &str,
    locale: AppLocale,
) -> String {
    if is_rec {
        t(locale, I18N_KEY_CHAT_VOICE_RECORDING).to_string()
    } else if is_busy {
        t(locale, I18N_KEY_CHAT_VOICE_TRANSCRIBING).to_string()
    } else {
        raw.replace(['\r', '\n'], CHAT_VOICE_NOTICE_LINE_SEP)
            .trim()
            .to_string()
    }
}

/// Mounts a permanent reactive voice/TTS status and error toast banner updated via fine-grained `Effect` with one-click dismissal so recording or TTS errors surface clearly without rebuilding sibling toolbar controls.
///
/// # Arguments
///
/// - `ThemeTokens` - Active live design tokens.
/// - `bool` - `true` on compact mobile viewports.
/// - `Signal<bool>` - Reactive recording-active signal.
/// - `Signal<bool>` - Reactive background-transcription busy signal.
/// - `Signal<String>` - Reactive transient voice notice message signal.
/// - `Signal<bool>` - Reactive structured error-severity signal for the voice notice.
/// - `Signal<AppLocale>` - Reactive active UI locale signal.
///
/// # Returns
///
/// - `NodeId` - Mounted reactive voice notice banner handle.
#[must_use]
fn mount_composer_voice_notice(
    tokens: ThemeTokens,
    is_compact: bool,
    voice_recording_sig: Signal<bool>,
    voice_busy_sig: Signal<bool>,
    voice_notice_sig: Signal<String>,
    voice_notice_err_sig: Signal<bool>,
    locale_sig: Signal<AppLocale>,
) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let init_lp: ThemePalette = init_tok.get_palette();
    let init_lg: ThemeGeometry = init_tok.get_geometry();
    let notice_max_w: f32 = if is_compact {
        CHAT_VOICE_NOTICE_MAX_WIDTH_COMPACT_PX
    } else {
        CHAT_VOICE_NOTICE_MAX_WIDTH_PX
    };
    let init_rec: bool = voice_recording_sig.get_untracked();
    let init_busy: bool = voice_busy_sig.get_untracked();
    let init_raw: String = voice_notice_sig.get_untracked();
    let init_loc: AppLocale = locale_sig.get_untracked();
    let init_text: String =
        resolve_composer_voice_notice_text(init_rec, init_busy, init_raw.as_str(), init_loc);
    let init_err: bool = !init_rec
        && !init_busy
        && !init_raw.trim().is_empty()
        && voice_notice_err_sig.get_untracked();
    let err_flag_sig: Signal<bool> = Signal::new(init_err);
    let init_bg: Color = if init_err {
        ThemeTokens::blend_over(init_lp.get_destructive().with_alpha(26), init_lp.get_card())
    } else {
        init_lp.get_muted()
    };
    let init_border: Color = if init_err {
        init_lp.get_destructive().with_alpha(140)
    } else {
        init_lp.get_border()
    };
    let init_fg: Color = if init_err {
        init_lp.readable_foreground_with(init_lp.get_destructive(), init_bg)
    } else {
        init_lp.readable_foreground_with(init_lp.get_foreground(), init_bg)
    };
    let txt_style: Style = style! {
        Text::Size(Length::Number(11.5))
        Text::Weight(if init_err { FontWeight::Medium } else { FontWeight::Normal })
        Text::Color(init_fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let dismiss_icon_style: Style = style! {
        Width::Size(Length::Number(11.0))
        Height::Size(Length::Number(11.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_dismiss = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let fg: Color = if err_flag_sig.get_untracked() {
            lp.get_destructive()
        } else {
            lp.get_muted_foreground()
        };
        draw_exquisite_icon_by_key(ICON_KEY_CLOSE, bounds, dl, fg);
    };
    let dismiss_btn_style: Style = style! {
        Width::Size(Length::Number(20.0))
        Height::Size(Length::Number(20.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let banner_style: Style = style! {
        if init_text.is_empty() { Layout::Display(Display::None) } else { Layout::Display(Display::Flex) }
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::new(4.0, 8.0, 4.0, 10.0))
        Paint::Background(init_bg)
        Paint::Border(Border::new(init_lg.get_border_width(), init_border))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Number(notice_max_w))
    };
    let mut txt_node: NodeId = NodeId::default();
    let mut dismiss_icon_node: NodeId = NodeId::default();
    let banner_node: NodeId = view! {
        row {
            style: banner_style
            role: A11yRole::Group
            text {
                node_ref: txt_node
                style: txt_style
                { init_text }
            }
            row {
                style: dismiss_btn_style
                role: A11yRole::Button
                a11y_label: t(init_loc, I18N_KEY_CHAT_A11Y_VOICE_NOTICE_DISMISS).to_string()
                on_click: move |_: &Event| {
                    let _: bool = voice_notice_err_sig.set_if_changed(false);
                    let _: bool = voice_notice_sig.set_if_changed(String::new());
                }
                canvas {
                    node_ref: dismiss_icon_node
                    style: dismiss_icon_style
                    painter: paint_dismiss
                }
            }
        }
    };
    let ctx: Context = Context::current();
    let h_scene: SceneHandle = ctx.get_scene().clone();
    let (notice_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let is_rec: bool = voice_recording_sig.get();
            let is_busy: bool = voice_busy_sig.get();
            let raw: String = voice_notice_sig.get();
            let raw_err: bool = voice_notice_err_sig.get();
            let cur_loc: AppLocale = locale_sig.get();
            let next_text: String =
                resolve_composer_voice_notice_text(is_rec, is_busy, raw.as_str(), cur_loc);
            let next_err: bool = !is_rec && !is_busy && !raw.trim().is_empty() && raw_err;
            let _: bool = err_flag_sig.set_if_changed(next_err);
            let next_display: Display = if next_text.is_empty() {
                Display::None
            } else {
                Display::Flex
            };
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let next_bg: Color = if next_err {
                ThemeTokens::blend_over(lp.get_destructive().with_alpha(26), lp.get_card())
            } else {
                lp.get_muted()
            };
            let next_border: Color = if next_err {
                lp.get_destructive().with_alpha(140)
            } else {
                lp.get_border()
            };
            let next_fg: Color = if next_err {
                lp.readable_foreground_with(lp.get_destructive(), next_bg)
            } else {
                lp.readable_foreground_with(lp.get_foreground(), next_bg)
            };
            h_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(banner_node) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(next_display);
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_bg))
                            .set_border(Border::new(lg.get_border_width(), next_border));
                        tree.mark_dirty(banner_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(tnode) = tree.get_node_mut(txt_node) {
                        let _: &mut TextStyle = tnode
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(next_fg)
                            .set_weight(if next_err {
                                FontWeight::Medium
                            } else {
                                FontWeight::Normal
                            });
                        let _: &mut SceneNode = tnode.set_kind(NodeKind::Text(next_text));
                        let dirty_flags: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                        tree.mark_dirty(txt_node, dirty_flags | DIRTY_PAINT);
                    }
                    tree.mark_dirty(dismiss_icon_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            mark_chat_subtree_theme_owned(tree, banner_node);
            tree.attach_scope(banner_node, notice_scope);
        },
        (),
    );
    banner_node
}

/// Paints a GPU vector annular circular context-window progress gauge with concentric outer and inner circle borders and clockwise progress fill between them.
///
/// # Arguments
///
/// - `u8` - Context window occupancy percentage (`0..=100`).
/// - `Rect` - Target canvas bounding box in logical pixels.
/// - `&mut DisplayList` - Destination GPU display list.
/// - `ThemeTokens` - Base design tokens remapped live on every paint.
fn draw_context_ring_gauge(pct: u8, bounds: Rect, dl: &mut DisplayList, base_tok: ThemeTokens) {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(base_tok);
    let pal: ThemePalette = live_tok.get_palette();
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let outer_r: f32 = (bounds.get_width().min(bounds.get_height()) * 0.5 - 0.5).max(5.5);
    let inner_r: f32 = (outer_r * 0.54).max(2.6);
    let fill_outer_r: f32 = (outer_r - 0.55).max(inner_r + 1.0);
    let ratio: f32 = (pct.min(100) as f32) / 100.0;
    let fill_color: Color = if pct >= CHAT_CONTEXT_RING_CRIT_PCT {
        pal.get_destructive()
    } else if pct >= CHAT_CONTEXT_RING_WARN_PCT {
        pal.get_warning()
    } else {
        pal.get_primary()
    };
    let track_bg: Color = pal.get_muted();
    let border_col: Color = pal.get_border();
    let outer_rect: Rect = Rect::new(cx - outer_r, cy - outer_r, outer_r * 2.0, outer_r * 2.0);
    let inner_rect: Rect = Rect::new(cx - inner_r, cy - inner_r, inner_r * 2.0, inner_r * 2.0);
    dl.push(DrawCommand::FillRoundedRect {
        rect: outer_rect,
        color: track_bg,
        radius: CornerRadius::all(outer_r),
        border: Border::new(1.0, border_col),
    });
    if ratio > 0.001 {
        let total_sweep: f32 = ratio * ICON_TAU;
        let segs: usize = ((CHAT_CONTEXT_RING_SEGMENTS as f32) * ratio)
            .ceil()
            .max(1.0) as usize;
        let start_angle: f32 = -ICON_PI * 0.5;
        for step in 0..segs {
            let a0: f32 = start_angle + total_sweep * (step as f32) / (segs as f32);
            let a1: f32 = start_angle + total_sweep * ((step + 1) as f32) / (segs as f32);
            let p_in0: Point = Point::new(cx + inner_r * a0.cos(), cy + inner_r * a0.sin());
            let p_out0: Point =
                Point::new(cx + fill_outer_r * a0.cos(), cy + fill_outer_r * a0.sin());
            let p_out1: Point =
                Point::new(cx + fill_outer_r * a1.cos(), cy + fill_outer_r * a1.sin());
            let p_in1: Point = Point::new(cx + inner_r * a1.cos(), cy + inner_r * a1.sin());
            dl.push(DrawCommand::Triangle {
                p0: p_in0,
                p1: p_out0,
                p2: p_out1,
                color: fill_color,
            });
            dl.push(DrawCommand::Triangle {
                p0: p_in0,
                p1: p_out1,
                p2: p_in1,
                color: fill_color,
            });
        }
    }
    dl.push(DrawCommand::FillRoundedRect {
        rect: inner_rect,
        color: pal.get_card(),
        radius: CornerRadius::all(inner_r),
        border: Border::new(1.0, border_col),
    });
    dl.push(DrawCommand::FillRoundedRect {
        rect: outer_rect,
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(outer_r),
        border: Border::new(1.0, border_col),
    });
}

/// Mounts a compact Mission Charter section card with title and wrappable body text.
///
/// # Arguments
///
/// - `String` - Section heading label.
/// - `String` - Body content lines.
/// - `ThemePalette` - Active theme color palette.
/// - `ThemeGeometry` - Active theme geometry tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted charter section card handle.
#[must_use]
fn mount_charter_section_card(
    title: String,
    body: String,
    pal: ThemePalette,
    geo: ThemeGeometry,
) -> NodeId {
    let sec_card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(7.0, 10.0, 7.0, 10.0))
        Paint::Background(pal.get_background())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Flex::Shrink(FlexFactor::None)
    };
    let sec_title_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_muted_foreground())
    };
    let sec_body_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Color(pal.get_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    view! {
        column {
            style: sec_card_style
            text {
                style: sec_title_style
                { title }
            }
            text {
                style: sec_body_style
                { body }
            }
        }
    }
}

/// Formats a raw call argument or output string as indented JSON when valid, returning `(formatted_text, is_valid_json)`.
///
/// # Arguments
///
/// - `&str` - Raw argument JSON or output payload string.
/// - `&str` - Fallback string returned when `raw` is empty or whitespace.
/// - `bool` - Whether the empty fallback itself represents JSON (such as `"{}"`).
///
/// # Returns
///
/// - `(String, bool)` - Tuple of `(display_text, is_json)`.
#[must_use]
fn pretty_format_trace_payload_typed(
    raw: &str,
    empty_fallback: &str,
    empty_is_json: bool,
) -> (String, bool) {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return (empty_fallback.to_string(), empty_is_json);
    }
    if let Ok(parsed) = from_str::<Value>(trimmed)
        && let Ok(pretty) = to_string_pretty(&parsed)
    {
        return (pretty, true);
    }
    (trimmed.to_string(), false)
}

/// Formats the compact single-line header target label for an [`AgentCallRecord`], surfacing the shell command inline for `run_command` tool calls.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record to summarize.
///
/// # Returns
///
/// - `String` - Concise header target label (e.g. `run_command · $ cargo test` or `$ echo hi`).
#[must_use]
pub(crate) fn format_call_record_display_target(record: &AgentCallRecord) -> String {
    let base: String =
        collapse_single_line_summary(&record.display_target(), CHAT_CALL_HEADER_DETAIL_MAX_CHARS);
    if record.get_name().as_str() == TOOL_RUN_COMMAND
        && let Ok(val) = from_str::<Value>(record.get_arguments_json().trim())
        && let Some(cmd) = val
            .get(JKEY_COMMAND)
            .and_then(|v: &Value| v.as_str())
            .map(|s: &str| collapse_single_line_summary(s, CHAT_CALL_HEADER_DETAIL_MAX_CHARS))
            .filter(|s: &String| !s.is_empty())
    {
        return format!("{base}{CHAT_CALL_TARGET_SEP}$ {cmd}");
    }
    base
}

/// Formats an [`AgentCallRecord`] execution output payload for display inside `EuvCodeBlock`, unwrapping shell `run_command` JSON into readable multi-line stdout/stderr when applicable.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record whose output should be displayed.
/// - `AppLocale` - Active UI locale for localized status headers and empty-output fallbacks.
///
/// # Returns
///
/// - `(String, &'static str)` - Tuple of `(display_text, syntax_language_tag)`.
#[must_use]
fn format_call_record_output_for_display(
    record: &AgentCallRecord,
    locale: AppLocale,
) -> (String, &'static str) {
    let trimmed: &str = record.get_output_text().trim();
    if trimmed.is_empty() {
        return (
            t(locale, I18N_KEY_INSPECTOR_OUTPUT_PENDING).to_string(),
            CHAT_CODE_LANG_TEXT,
        );
    }
    if record.get_name().as_str() == TOOL_RUN_COMMAND
        && let Ok(parsed) = from_str::<Value>(trimmed)
        && let Some(obj) = parsed.as_object()
        && let Some(exit_code) = obj.get(JKEY_EXIT_CODE).and_then(|v: &Value| v.as_i64())
        && obj.contains_key(JKEY_STDOUT)
    {
        let dur_ms: u64 = obj
            .get(JKEY_DURATION_MS)
            .and_then(|v: &Value| v.as_u64())
            .unwrap_or(0);
        let cwd: &str = obj
            .get(JKEY_CWD)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .trim();
        let stdout_str: &str = obj
            .get(JKEY_STDOUT)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        let stderr_str: &str = obj
            .get(JKEY_STDERR)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        let mut sections: Vec<String> = Vec::with_capacity(3);
        let code_text: String = exit_code.to_string();
        let ms_text: String = dur_ms.to_string();
        let header: String = if cwd.is_empty() {
            t_replace(
                locale,
                I18N_KEY_COMMON_EXIT_CODE,
                &[
                    (I18N_PH_CODE, code_text.as_str()),
                    (I18N_PH_MS, ms_text.as_str()),
                ],
            )
        } else {
            t_replace(
                locale,
                I18N_KEY_COMMON_EXIT_CODE_CWD,
                &[
                    (I18N_PH_CODE, code_text.as_str()),
                    (I18N_PH_MS, ms_text.as_str()),
                    (I18N_PH_CWD, cwd),
                ],
            )
        };
        sections.push(header);
        let has_stdout: bool = !stdout_str.trim().is_empty();
        let has_stderr: bool = !stderr_str.trim().is_empty();
        let stdout_tag: &str = t(locale, I18N_KEY_CHAT_STDOUT_LABEL);
        let stderr_tag: &str = t(locale, I18N_KEY_CHAT_STDERR_LABEL);
        if has_stdout && has_stderr {
            sections.push(format!("[{stdout_tag}]\n{stdout_str}"));
            sections.push(format!("[{stderr_tag}]\n{stderr_str}"));
        } else if has_stdout {
            sections.push(stdout_str.to_string());
        } else if has_stderr {
            sections.push(format!("[{stderr_tag}]\n{stderr_str}"));
        } else {
            sections.push(t(locale, I18N_KEY_COMMON_NO_OUTPUT).to_string());
        }
        return (sections.join("\n\n"), CHAT_CODE_LANG_TEXT);
    }
    let (pretty_output, out_is_json): (String, bool) = pretty_format_trace_payload_typed(
        record.get_output_text(),
        t(locale, I18N_KEY_INSPECTOR_OUTPUT_PENDING),
        false,
    );
    let lang: &'static str = if out_is_json {
        CHAT_CODE_LANG_JSON
    } else {
        CHAT_CODE_LANG_TEXT
    };
    (pretty_output, lang)
}

/// Resolves `(dot_color, badge_bg, badge_fg)` theme colors for an [`AgentCallStatus`] indicator.
///
/// # Arguments
///
/// - `AgentCallStatus` - Lifecycle status of the execution call.
/// - `ThemePalette` - Active theme color palette.
///
/// # Returns
///
/// - `(Color, Color, Color)` - Tuple of `(status_dot_color, badge_background, badge_foreground)`.
#[must_use]
fn call_status_colors(status: AgentCallStatus, pal: ThemePalette) -> (Color, Color, Color) {
    let card_bg: Color = pal.get_card();
    match status {
        AgentCallStatus::Running => {
            let dot: Color = pal.get_primary();
            let bg: Color = ThemeTokens::blend_over(dot.with_alpha(26), card_bg);
            let fg: Color = pal.readable_foreground_with(dot, bg);
            (dot, bg, fg)
        }
        AgentCallStatus::Succeeded => {
            let dot: Color = pal.get_success();
            let bg: Color = ThemeTokens::blend_over(dot.with_alpha(26), card_bg);
            let fg: Color = pal.readable_foreground_with(pal.get_foreground(), bg);
            (dot, bg, fg)
        }
        AgentCallStatus::Failed => {
            let dot: Color = pal.get_destructive();
            let bg: Color = ThemeTokens::blend_over(dot.with_alpha(28), card_bg);
            let fg: Color = pal.readable_foreground_with(dot, bg);
            (dot, bg, fg)
        }
        AgentCallStatus::AwaitingApproval => {
            let dot: Color = pal.get_warning();
            let bg: Color = ThemeTokens::blend_over(dot.with_alpha(32), card_bg);
            let fg: Color = pal.readable_foreground_with(pal.get_foreground(), bg);
            (dot, bg, fg)
        }
        AgentCallStatus::Cancelled => {
            let dot: Color = pal.get_muted_foreground();
            let bg: Color = ThemeTokens::blend_over(dot.with_alpha(26), card_bg);
            let fg: Color = pal.readable_foreground_with(pal.get_foreground(), bg);
            (dot, bg, fg)
        }
    }
}

/// Mounts a compact theme-tokenized pill chip for drawer filters, copy actions, and skill load toggles.
///
/// # Arguments
///
/// - `Option<&'static str>` - Optional leading vector icon key.
/// - `&str` - Visible chip label text.
/// - `&str` - Accessibility button label.
/// - `bool` - `true` when selected/active.
/// - `ThemeTokens` - Active design tokens.
/// - `ClickFn` - Click event callback.
///
/// # Returns
///
/// - `NodeId` - Mounted compact pill chip node handle.
fn mount_inspector_mini_chip<ClickFn>(
    icon_key: Option<&'static str>,
    label: &str,
    a11y_label: &str,
    selected: bool,
    tokens: ThemeTokens,
    on_click_fn: ClickFn,
) -> NodeId
where
    ClickFn: Fn(&Event) + 'static,
{
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (bg, fg, border_col, hover_bg): (Color, Color, Color, Color) = if selected {
        let active_bg: Color = pal.get_primary();
        let active_fg: Color =
            pal.readable_foreground_with(pal.get_primary_foreground(), active_bg);
        let active_hover: Color =
            ThemeTokens::blend_over(pal.get_foreground().with_alpha(24), active_bg);
        (active_bg, active_fg, active_bg, active_hover)
    } else {
        (
            pal.get_muted(),
            pal.get_foreground(),
            pal.get_border(),
            pal.get_accent(),
        )
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg)
        Text::Overflow(TextOverflow::Clip)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let chip_rad: f32 = geo.get_radius_md();
    let chip_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(CHAT_INSPECTOR_MINI_CHIP_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(0.0, 9.0, 0.0, 9.0))
        Paint::Background(bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(chip_rad))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let label_owned: String = label.to_string();
    let a11y_owned: String = a11y_label.to_string();
    let chip_node: NodeId = view! {
        row {
            style: chip_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click_fn
        }
    };
    let icon_opt: Option<NodeId> = icon_key.map(|key: &'static str| {
        let icon_style: Style = style! {
            Width::Size(Length::Number(11.0))
            Height::Size(Length::Number(11.0))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
            let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
            let mapped_fg: Color = if selected {
                cur_pal.readable_foreground_with(
                    cur_pal.get_primary_foreground(),
                    cur_pal.get_primary(),
                )
            } else {
                cur_pal.get_foreground()
            };
            draw_exquisite_icon_by_key(key, bounds, dl, mapped_fg);
        };
        view! {
            canvas {
                style: icon_style
                painter: paint_icon
            }
        }
    });
    let text_node: NodeId = view! {
        text {
            style: lbl_style
            { label_owned }
        }
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(chip_rad))
    }
    .get_paint();
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(ic) = icon_opt {
                tree.append_child(chip_node, ic);
            }
            tree.append_child(chip_node, text_node);
            if let Some(node) = tree.get_node_mut(chip_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    chip_node
}

/// Mounts a sleek per-card reactive collapsible call record card showing category badge, target name, status dot, latency, and click-to-expand Input JSON + Result/Error payload without rebuilding sibling messages.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record to render.
/// - `&AgentClientState` - Shared reactive client state handling expand toggles and clipboard logging.
/// - `ThemeTokens` - Active design tokens.
///
/// Mounts a standalone collapsible tool/MCP/skill call card with status ring, category micro-icon, two-tone target row, compact outcome preview, and selectable input/output code blocks.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record to render.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted call record card node handle.
#[must_use]
fn mount_call_record_card(
    record: &AgentCallRecord,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    mount_call_record_branch(record, state, tokens, false)
}

/// Mounts the structured expanded inspector panel for a single tool/MCP/skill call record inside an [`EuvErrorBoundary`], featuring Formatted/Raw `EuvSegmented`, Preview/Full height toggle, Open File action, Copy All action, `EuvDiffViewer` for `edit_file`, filename-aware `EuvCodeBlock` for file reads/writes, exit-code badge + stdout/stderr blocks for `run_command`, and `EuvJsonTree` for structured JSON payloads.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record to inspect.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted error-boundary-isolated structured call inspector handle.
#[must_use]
fn mount_structured_call_inspector(
    record: &AgentCallRecord,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let owned_record: AgentCallRecord = record.clone();
    let st_inner: AgentClientState = state.clone();
    let boundary_name: String = format!("{CHAT_CALL_INSPECTOR_BOUNDARY_PREFIX}{}", record.get_id());
    let eb_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let mut boundary: EuvErrorBoundary = EuvErrorBoundary::new(boundary_name, tokens)
        .content(move || -> NodeId {
            let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
            let lp: ThemePalette = live_tok.get_palette();
            let detail_loc: AppLocale = st_inner.active_locale_untracked();
            let view_mode_sig: Signal<usize> = Signal::new(0);
            let full_height_sig: Signal<bool> = Signal::new(false);
            let cat_display: &str =
                I18nLabels::agent_call_category_display(detail_loc, owned_record.get_category());
            let compact_target: String = collapse_single_line_summary(
                &owned_record.display_target(),
                CHAT_CALL_HEADER_DETAIL_MAX_CHARS,
            );
            let meta_caption: String = if owned_record.get_timestamp().trim().is_empty() {
                format!(
                    "{cat_display}{CHAT_CALL_TARGET_SEP}{}{CHAT_CALL_TARGET_SEP}{compact_target}",
                    owned_record.get_source_label()
                )
            } else {
                format!(
                    "{cat_display}{CHAT_CALL_TARGET_SEP}{}{CHAT_CALL_TARGET_SEP}{compact_target}{CHAT_CALL_TARGET_SEP}{}",
                    owned_record.get_source_label(),
                    owned_record.get_timestamp()
                )
            };
            let meta_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(11.0))
                Text::Color(lp.get_muted_foreground())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Text::SelectMode(TextSelectMode::SelectAndCopy)
            };
            let seg_options: Vec<String> = vec![
                t(detail_loc, I18N_KEY_CHAT_CALL_VIEW_FORMATTED).to_string(),
                t(detail_loc, I18N_KEY_CHAT_CALL_VIEW_RAW).to_string(),
            ];
            let seg_node: NodeId = view! {
                EuvSegmented {
                    options: seg_options
                    selected: view_mode_sig
                    tokens: live_tok
                }
            };
            let file_path_opt: Option<String> = extract_call_file_path(&owned_record);
            let action_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(6.0))
                Flex::Shrink(FlexFactor::None)
            };
            let height_lbl_init: String =
                t(detail_loc, I18N_KEY_CHAT_CALL_HEIGHT_FULL).to_string();
            let height_btn: NodeId = mount_inspector_mini_chip(
                None,
                &height_lbl_init,
                &height_lbl_init,
                false,
                live_tok,
                move |_: &Event| {
                    let next_full: bool = !full_height_sig.get_untracked();
                    let _: bool = full_height_sig.set(next_full);
                },
            );
            let open_file_btn_opt: Option<NodeId> = file_path_opt.as_ref().map(|fpath: &String| {
                let st_open: AgentClientState = st_inner.clone();
                let open_path: String = fpath.clone();
                let open_title: String = Path::new(fpath)
                    .file_name()
                    .and_then(|n: &OsStr| n.to_str())
                    .unwrap_or(fpath.as_str())
                    .to_string();
                let open_lbl: &str = t(detail_loc, I18N_KEY_CHAT_CALL_OPEN_FILE);
                mount_inspector_mini_chip(
                    None,
                    open_lbl,
                    open_lbl,
                    false,
                    live_tok,
                    move |_: &Event| {
                        st_open.open_local_file_preview(&open_path, &open_title);
                    },
                )
            });
            let copy_all_payload: String = format!(
                "{}\n\n{}\n{}\n\n{}\n{}",
                owned_record.display_target(),
                t(detail_loc, I18N_KEY_COMMON_INPUT),
                owned_record.get_arguments_json().trim(),
                t(detail_loc, I18N_KEY_INSPECTOR_OUTPUT_LABEL),
                owned_record.get_output_text().trim(),
            );
            let st_copy_all: AgentClientState = st_inner.clone();
            let copy_all_lbl: &str = t(detail_loc, I18N_KEY_CHAT_CALL_COPY_ALL);
            let copy_all_btn: NodeId = mount_inspector_mini_chip(
                Some(ICON_KEY_COPY),
                copy_all_lbl,
                copy_all_lbl,
                false,
                live_tok,
                move |_: &Event| {
                    let copy_loc: AppLocale = st_copy_all.active_locale_untracked();
                    handle_chat_copy_snippet(
                        &st_copy_all,
                        &copy_all_payload,
                        t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                    );
                },
            );
            let rec_body: AgentCallRecord = owned_record.clone();
            let st_body: AgentClientState = st_inner.clone();
            let fpath_body: Option<String> = file_path_opt;
            let build_payload_body = move || -> Vec<NodeId> {
                let is_raw: bool = view_mode_sig.get() == 1;
                let is_full: bool = full_height_sig.get();
                let b_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
                let bp: ThemePalette = b_tok.get_palette();
                let b_loc: AppLocale = st_body.active_locale_untracked();
                let out_max_h: f32 = if is_full {
                    CHAT_CALL_FULL_MAX_HEIGHT_PX
                } else {
                    CHAT_CALL_OUTPUT_MAX_HEIGHT_PX
                };
                let in_max_h: f32 = if is_full {
                    CHAT_CALL_FULL_MAX_HEIGHT_PX
                } else {
                    CHAT_CALL_INPUT_MAX_HEIGHT_PX
                };
                let out_heading: &str = if rec_body.get_status() == AgentCallStatus::Failed {
                    t(b_loc, I18N_KEY_INSPECTOR_ERROR_LABEL)
                } else {
                    t(b_loc, I18N_KEY_INSPECTOR_OUTPUT_LABEL)
                };
                let sec_lbl_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(bp.get_muted_foreground())
                };
                let sec_lbl_out_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(if rec_body.get_status() == AgentCallStatus::Failed {
                        bp.get_destructive()
                    } else {
                        bp.get_muted_foreground()
                    })
                };
                let section_row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let mut nodes: Vec<NodeId> = Vec::with_capacity(6);
                let raw_args: &str = rec_body.get_arguments_json().trim();
                let has_non_empty_args: bool = !is_empty_json_payload(raw_args);
                let raw_out: &str = rec_body.get_output_text().trim();
                if is_raw {
                    if has_non_empty_args {
                        let (pretty_args, args_is_json): (String, bool) =
                            pretty_format_trace_payload_typed(raw_args, CHAT_CALL_EMPTY_JSON_OBJ, true);
                        let in_lang: &str = if args_is_json {
                            CHAT_CODE_LANG_JSON
                        } else {
                            CHAT_CODE_LANG_TEXT
                        };
                        let st_ci: AgentClientState = st_body.clone();
                        nodes.push(view! {
                            row {
                                style: section_row_style
                                text {
                                    style: sec_lbl_style
                                    { t(b_loc, I18N_KEY_COMMON_INPUT) }
                                }
                                text {
                                    style: sec_lbl_style
                                    { in_lang.to_ascii_uppercase() }
                                }
                            }
                        });
                        nodes.push(view! {
                            EuvCodeBlock {
                                code: pretty_args
                                tokens: b_tok
                                language: in_lang
                                size_mode: EuvCodeBlockSizeMode::Fixed
                                max_height: in_max_h
                                collapsed_by_default: false
                                text_select: TextSelectMode::SelectAndCopy
                                on_copy: move |raw_code: &str| {
                                    let copy_loc: AppLocale = st_ci.active_locale_untracked();
                                    handle_chat_copy_snippet(
                                        &st_ci,
                                        raw_code,
                                        t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                    );
                                }
                            }
                        });
                    }
                    let (pretty_out, out_is_json): (String, bool) =
                        pretty_format_trace_payload_typed(
                            raw_out,
                            t(b_loc, I18N_KEY_INSPECTOR_OUTPUT_PENDING),
                            false,
                        );
                    let out_lang: &str = if out_is_json {
                        CHAT_CODE_LANG_JSON
                    } else {
                        CHAT_CODE_LANG_TEXT
                    };
                    let st_co: AgentClientState = st_body.clone();
                    nodes.push(view! {
                        row {
                            style: section_row_style
                            text {
                                style: sec_lbl_out_style
                                { out_heading }
                            }
                            text {
                                style: sec_lbl_style
                                { out_lang.to_ascii_uppercase() }
                            }
                        }
                    });
                    nodes.push(view! {
                        EuvCodeBlock {
                            code: pretty_out
                            tokens: b_tok
                            language: out_lang
                            size_mode: EuvCodeBlockSizeMode::Fixed
                            max_height: out_max_h
                            collapsed_by_default: false
                            text_select: TextSelectMode::SelectAndCopy
                            on_copy: move |raw_code: &str| {
                                let copy_loc: AppLocale = st_co.active_locale_untracked();
                                handle_chat_copy_snippet(
                                    &st_co,
                                    raw_code,
                                    t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                );
                            }
                        }
                    });
                    return nodes;
                }
                let lower_name: String = rec_body.get_name().to_ascii_lowercase();
                if lower_name == TOOL_EDIT_FILE
                    && let Some((old_text, new_text, added, removed)) =
                        extract_edit_diff_pair(&rec_body)
                {
                    let fpath: String = fpath_body.clone().unwrap_or_default();
                    let diff_lang: EuvCodeLanguage = EuvCodeLanguage::from_filename(&fpath);
                    let old_title: String = if fpath.is_empty() {
                        t(b_loc, I18N_KEY_COMMON_BEFORE).to_string()
                    } else {
                        format!("{} ({fpath})", t(b_loc, I18N_KEY_COMMON_BEFORE))
                    };
                    let new_title: String = format!(
                        "{} (+{added} -{removed})",
                        t(b_loc, I18N_KEY_COMMON_AFTER)
                    );
                    let diff_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::Shrink(FlexFactor::None)
                    };
                    nodes.push(view! {
                        EuvDiffViewer {
                            old_text: old_text
                            new_text: new_text
                            tokens: b_tok
                            old_title: old_title
                            new_title: new_title
                            language: diff_lang
                            mode: DiffViewMode::Unified
                            max_height: out_max_h
                            text_select: TextSelectMode::SelectAndCopy
                            style: diff_style
                        }
                    });
                    nodes.push(view! {
                        row {
                            style: section_row_style
                            text {
                                style: sec_lbl_out_style
                                { out_heading }
                            }
                        }
                    });
                    if !raw_out.is_empty() {
                        let (pretty_out, out_lang): (String, &'static str) =
                            format_call_record_output_for_display(&rec_body, b_loc);
                        let st_co: AgentClientState = st_body.clone();
                        nodes.push(view! {
                            EuvCodeBlock {
                                code: pretty_out
                                tokens: b_tok
                                language: out_lang
                                size_mode: EuvCodeBlockSizeMode::Fixed
                                max_height: in_max_h
                                collapsed_by_default: false
                                text_select: TextSelectMode::SelectAndCopy
                                on_copy: move |raw_code: &str| {
                                    let copy_loc: AppLocale = st_co.active_locale_untracked();
                                    handle_chat_copy_snippet(
                                        &st_co,
                                        raw_code,
                                        t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                    );
                                }
                            }
                        });
                    }
                    return nodes;
                }
                if lower_name == TOOL_RUN_COMMAND {
                    let args_obj: Option<Map<String, Value>> = parse_call_args_object(&rec_body);
                    let cmd_str: String = args_obj
                        .as_ref()
                        .and_then(|o: &Map<String, Value>| call_arg_str(o, &[JKEY_COMMAND]))
                        .unwrap_or("")
                        .to_string();
                    let parsed_out: Option<Map<String, Value>> = from_str::<Value>(raw_out)
                        .ok()
                        .and_then(|v: Value| v.as_object().cloned());
                    let exit_code_opt: Option<i64> = parsed_out
                        .as_ref()
                        .and_then(|o: &Map<String, Value>| o.get(JKEY_EXIT_CODE))
                        .and_then(|v: &Value| v.as_i64());
                    let cwd_opt: Option<String> = parsed_out
                        .as_ref()
                        .and_then(|o: &Map<String, Value>| call_arg_str(o, &[JKEY_CWD]))
                        .map(str::to_string)
                        .or_else(|| {
                            args_obj
                                .as_ref()
                                .and_then(|o: &Map<String, Value>| call_arg_str(o, &[JKEY_CWD]))
                                .map(str::to_string)
                        });
                    if !cmd_str.is_empty() || exit_code_opt.is_some() {
                        let cmd_bar_style: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Flex::Direction(FlexDirection::Row)
                            Flex::Wrap(FlexWrap::Wrap)
                            Flex::AlignItems(AlignItems::Center)
                            Flex::JustifyContent(JustifyContent::SpaceBetween)
                            Space::Gap(Length::Number(6.0))
                            Space::Padding(Edges::new(6.0, 8.0, 6.0, 8.0))
                            Paint::Background(bp.get_muted())
                            Paint::Radius(Length::Number(b_tok.get_geometry().get_radius_sm()))
                        };
                        let cmd_txt_style: Style = style! {
                            Text::Family(FontFamily::Monospace)
                            Text::Size(Length::Number(11.5))
                            Text::Weight(FontWeight::Medium)
                            Text::Color(bp.get_foreground())
                            Flex::Grow(FlexFactor::One)
                            Flex::Shrink(FlexFactor::One)
                            Width::Min(Length::Number(0.0))
                            Text::Overflow(TextOverflow::Wrap)
                            Text::SelectMode(TextSelectMode::SelectAndCopy)
                        };
                        let cmd_display: String = if cmd_str.starts_with('$') {
                            cmd_str
                        } else {
                            format!("$ {cmd_str}")
                        };
                        let exit_badge_opt: Option<NodeId> = exit_code_opt.map(|code: i64| {
                            let tone: EuvTone = if code == 0 {
                                EuvTone::Success
                            } else {
                                EuvTone::Destructive
                            };
                            view! {
                                EuvBadge {
                                    label: format!("{CHAT_CALL_EXIT_BADGE_PREFIX}{code}")
                                    tone: tone
                                    tokens: b_tok
                                }
                            }
                        });
                        nodes.push(view! {
                            row {
                                style: cmd_bar_style
                                text {
                                    style: cmd_txt_style
                                    { cmd_display }
                                }
                                if let Some(badge_node) = exit_badge_opt {
                                    { badge_node }
                                }
                            }
                        });
                    }
                    if let Some(cwd) = cwd_opt {
                        let cwd_style: Style = style! {
                            Text::Family(FontFamily::Monospace)
                            Text::Size(Length::Number(10.5))
                            Text::Color(bp.get_muted_foreground())
                            Text::Overflow(TextOverflow::Ellipsis)
                        };
                        nodes.push(view! {
                            text {
                                style: cwd_style
                                { cwd }
                            }
                        });
                    }
                    nodes.push(view! {
                        row {
                            style: section_row_style
                            text {
                                style: sec_lbl_out_style
                                { out_heading }
                            }
                        }
                    });
                    if let Some(obj) = parsed_out
                        && obj.contains_key(JKEY_STDOUT)
                    {
                        let stdout_str: &str = obj
                            .get(JKEY_STDOUT)
                            .and_then(|v: &Value| v.as_str())
                            .unwrap_or("");
                        let stderr_str: &str = obj
                            .get(JKEY_STDERR)
                            .and_then(|v: &Value| v.as_str())
                            .unwrap_or("");
                        let has_stdout: bool = !stdout_str.trim().is_empty();
                        let has_stderr: bool = !stderr_str.trim().is_empty();
                        if has_stdout {
                            let st_co: AgentClientState = st_body.clone();
                            nodes.push(view! {
                                text {
                                    style: sec_lbl_style
                                    { t(b_loc, I18N_KEY_CHAT_STDOUT_LABEL) }
                                }
                            });
                            nodes.push(view! {
                                EuvCodeBlock {
                                    code: stdout_str.to_string()
                                    tokens: b_tok
                                    language: CHAT_CODE_LANG_TEXT
                                    size_mode: EuvCodeBlockSizeMode::Fixed
                                    max_height: out_max_h
                                    collapsed_by_default: false
                                    text_select: TextSelectMode::SelectAndCopy
                                    on_copy: move |raw_code: &str| {
                                        let copy_loc: AppLocale = st_co.active_locale_untracked();
                                        handle_chat_copy_snippet(
                                            &st_co,
                                            raw_code,
                                            t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                        );
                                    }
                                }
                            });
                        }
                        if has_stderr {
                            let st_ce: AgentClientState = st_body.clone();
                            let err_lbl_style: Style = style! {
                                Text::Size(Length::Number(11.0))
                                Text::Weight(FontWeight::SemiBold)
                                Text::Color(bp.get_destructive())
                            };
                            nodes.push(view! {
                                text {
                                    style: err_lbl_style
                                    { t(b_loc, I18N_KEY_CHAT_STDERR_LABEL) }
                                }
                            });
                            nodes.push(view! {
                                EuvCodeBlock {
                                    code: stderr_str.to_string()
                                    tokens: b_tok
                                    language: CHAT_CODE_LANG_TEXT
                                    size_mode: EuvCodeBlockSizeMode::Fixed
                                    max_height: out_max_h
                                    collapsed_by_default: false
                                    text_select: TextSelectMode::SelectAndCopy
                                    on_copy: move |raw_code: &str| {
                                        let copy_loc: AppLocale = st_ce.active_locale_untracked();
                                        handle_chat_copy_snippet(
                                            &st_ce,
                                            raw_code,
                                            t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                        );
                                    }
                                }
                            });
                        }
                        if !has_stdout && !has_stderr {
                            nodes.push(view! {
                                text {
                                    style: sec_lbl_style
                                    { t(b_loc, I18N_KEY_COMMON_NO_OUTPUT) }
                                }
                            });
                        }
                    } else {
                        let (pretty_out, out_lang): (String, &'static str) =
                            format_call_record_output_for_display(&rec_body, b_loc);
                        let st_co: AgentClientState = st_body.clone();
                        nodes.push(view! {
                            EuvCodeBlock {
                                code: pretty_out
                                tokens: b_tok
                                language: out_lang
                                size_mode: EuvCodeBlockSizeMode::Fixed
                                max_height: out_max_h
                                collapsed_by_default: false
                                text_select: TextSelectMode::SelectAndCopy
                                on_copy: move |raw_code: &str| {
                                    let copy_loc: AppLocale = st_co.active_locale_untracked();
                                    handle_chat_copy_snippet(
                                        &st_co,
                                        raw_code,
                                        t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                    );
                                }
                            }
                        });
                    }
                    return nodes;
                }
                if (lower_name == TOOL_READ_FILE || lower_name == TOOL_WRITE_FILE)
                    && let Some(ref fpath) = fpath_body
                {
                    let file_lang: EuvCodeLanguage = EuvCodeLanguage::from_filename(fpath);
                    if lower_name == TOOL_WRITE_FILE
                        && let Some(obj) = parse_call_args_object(&rec_body)
                        && let Some(content_str) = obj
                            .get(CHAT_CALL_ARG_KEY_CONTENT)
                            .and_then(|v: &Value| v.as_str())
                    {
                        let st_ci: AgentClientState = st_body.clone();
                        nodes.push(view! {
                            row {
                                style: section_row_style
                                text {
                                    style: sec_lbl_style
                                    { t(b_loc, I18N_KEY_COMMON_INPUT) }
                                }
                            }
                        });
                        nodes.push(view! {
                            EuvCodeBlock {
                                code: content_str.to_string()
                                tokens: b_tok
                                language: file_lang.clone()
                                filename: fpath.clone()
                                size_mode: EuvCodeBlockSizeMode::Fixed
                                max_height: out_max_h
                                collapsed_by_default: false
                                text_select: TextSelectMode::SelectAndCopy
                                on_copy: move |raw_code: &str| {
                                    let copy_loc: AppLocale = st_ci.active_locale_untracked();
                                    handle_chat_copy_snippet(
                                        &st_ci,
                                        raw_code,
                                        t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                    );
                                }
                            }
                        });
                    } else if lower_name == TOOL_READ_FILE && has_non_empty_args {
                        let (pretty_in, args_is_json): (String, bool) =
                            pretty_format_trace_payload_typed(
                                raw_args,
                                CHAT_CALL_EMPTY_JSON_OBJ,
                                true,
                            );
                        let in_lang: &'static str = if args_is_json {
                            CHAT_CODE_LANG_JSON
                        } else {
                            CHAT_CODE_LANG_TEXT
                        };
                        let st_ci: AgentClientState = st_body.clone();
                        nodes.push(view! {
                            row {
                                style: section_row_style
                                text {
                                    style: sec_lbl_style
                                    { t(b_loc, I18N_KEY_COMMON_INPUT) }
                                }
                            }
                        });
                        nodes.push(view! {
                            EuvCodeBlock {
                                code: pretty_in
                                tokens: b_tok
                                language: in_lang
                                size_mode: EuvCodeBlockSizeMode::Fixed
                                max_height: in_max_h
                                collapsed_by_default: false
                                text_select: TextSelectMode::SelectAndCopy
                                on_copy: move |raw_code: &str| {
                                    let copy_loc: AppLocale = st_ci.active_locale_untracked();
                                    handle_chat_copy_snippet(
                                        &st_ci,
                                        raw_code,
                                        t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                    );
                                }
                            }
                        });
                    }
                    let extracted_out: String = from_str::<Value>(raw_out)
                        .ok()
                        .and_then(|v: Value| {
                            v.as_object()
                                .and_then(|o: &Map<String, Value>| {
                                    o.get(CHAT_CALL_ARG_KEY_CONTENT)
                                        .and_then(|c: &Value| c.as_str())
                                })
                                .map(str::to_string)
                        })
                        .unwrap_or_else(|| {
                            if raw_out.is_empty() {
                                t(b_loc, I18N_KEY_INSPECTOR_OUTPUT_PENDING).to_string()
                            } else {
                                raw_out.to_string()
                            }
                        });
                    let st_co: AgentClientState = st_body.clone();
                    nodes.push(view! {
                        row {
                            style: section_row_style
                            text {
                                style: sec_lbl_out_style
                                { out_heading }
                            }
                        }
                    });
                    nodes.push(view! {
                        EuvCodeBlock {
                            code: extracted_out
                            tokens: b_tok
                            language: if lower_name == TOOL_READ_FILE {
                                file_lang
                            } else {
                                EuvCodeLanguage::from(CHAT_CODE_LANG_TEXT)
                            }
                            filename: fpath.clone()
                            size_mode: EuvCodeBlockSizeMode::Fixed
                            max_height: out_max_h
                            collapsed_by_default: false
                            text_select: TextSelectMode::SelectAndCopy
                            on_copy: move |raw_code: &str| {
                                let copy_loc: AppLocale = st_co.active_locale_untracked();
                                handle_chat_copy_snippet(
                                    &st_co,
                                    raw_code,
                                    t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                );
                            }
                        }
                    });
                    return nodes;
                }
                if has_non_empty_args {
                    let (pretty_args, args_is_json): (String, bool) =
                        pretty_format_trace_payload_typed(
                            raw_args,
                            CHAT_CALL_EMPTY_JSON_OBJ,
                            true,
                        );
                    let st_ci: AgentClientState = st_body.clone();
                    if args_is_json {
                        nodes.push(view! {
                            EuvJsonTree {
                                source: pretty_args
                                tokens: b_tok
                                title: t(b_loc, I18N_KEY_COMMON_INPUT).to_string()
                                default_expand_depth: 2
                                show_search: false
                                on_copy: move |raw_code: &str| {
                                    let copy_loc: AppLocale = st_ci.active_locale_untracked();
                                    handle_chat_copy_snippet(
                                        &st_ci,
                                        raw_code,
                                        t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                    );
                                }
                            }
                        });
                    } else {
                        nodes.push(view! {
                            row {
                                style: section_row_style
                                text {
                                    style: sec_lbl_style
                                    { t(b_loc, I18N_KEY_COMMON_INPUT) }
                                }
                            }
                        });
                        nodes.push(view! {
                            EuvCodeBlock {
                                code: pretty_args
                                tokens: b_tok
                                language: CHAT_CODE_LANG_TEXT
                                size_mode: EuvCodeBlockSizeMode::Fixed
                                max_height: in_max_h
                                collapsed_by_default: false
                                text_select: TextSelectMode::SelectAndCopy
                                on_copy: move |raw_code: &str| {
                                    let copy_loc: AppLocale = st_ci.active_locale_untracked();
                                    handle_chat_copy_snippet(
                                        &st_ci,
                                        raw_code,
                                        t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                    );
                                }
                            }
                        });
                    }
                }
                let (pretty_output, out_lang): (String, &'static str) =
                    format_call_record_output_for_display(&rec_body, b_loc);
                let out_is_json: bool = out_lang == CHAT_CODE_LANG_JSON;
                let st_co: AgentClientState = st_body.clone();
                nodes.push(view! {
                    row {
                        style: section_row_style
                        text {
                            style: sec_lbl_out_style
                            { out_heading }
                        }
                    }
                });
                if out_is_json && !is_empty_json_payload(raw_out) {
                    nodes.push(view! {
                        EuvJsonTree {
                            source: pretty_output
                            tokens: b_tok
                            title: out_heading.to_string()
                            default_expand_depth: 2
                            show_search: false
                            on_copy: move |raw_code: &str| {
                                let copy_loc: AppLocale = st_co.active_locale_untracked();
                                handle_chat_copy_snippet(
                                    &st_co,
                                    raw_code,
                                    t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                );
                            }
                        }
                    });
                } else {
                    nodes.push(view! {
                        EuvCodeBlock {
                            code: pretty_output
                            tokens: b_tok
                            language: out_lang
                            size_mode: EuvCodeBlockSizeMode::Fixed
                            max_height: out_max_h
                            collapsed_by_default: false
                            text_select: TextSelectMode::SelectAndCopy
                            on_copy: move |raw_code: &str| {
                                let copy_loc: AppLocale = st_co.active_locale_untracked();
                                handle_chat_copy_snippet(
                                    &st_co,
                                    raw_code,
                                    t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                                );
                            }
                        }
                    });
                }
                nodes
            };
            let payload_host_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(6.0))
                Flex::Shrink(FlexFactor::None)
            };
            let detail_col_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(6.0))
                Space::Padding(Edges::new(6.0, 10.0, 10.0, 10.0))
                Flex::Shrink(FlexFactor::None)
            };
            view! {
                column {
                    style: detail_col_style
                    text {
                        style: meta_style
                        { meta_caption }
                    }
                    { seg_node }
                    row {
                        style: action_row_style
                        { height_btn }
                        if let Some(open_btn) = open_file_btn_opt {
                            { open_btn }
                        }
                        { copy_all_btn }
                    }
                    column {
                        style: payload_host_style
                        bind_children: build_payload_body
                    }
                }
            }
        });
    let _: &mut EuvErrorBoundary = boundary.set_style(Some(eb_style));
    boundary.mount()
}

/// Mounts a call execution row either as a standalone flat-elevation bordered card (`in_tree == false`) or as a borderless hairline-separated row inside a multi-call execution burst card (`in_tree == true`).
///
/// # Arguments
///
/// - `&AgentCallRecord` - Execution trace record to render.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active live design tokens.
/// - `bool` - `true` when mounted as a borderless row inside a multi-call burst card.
///
/// # Returns
///
/// - `NodeId` - Mounted call record card or row node handle.
#[must_use]
fn mount_call_record_branch(
    record: &AgentCallRecord,
    state: &AgentClientState,
    tokens: ThemeTokens,
    in_tree: bool,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let card_loc: AppLocale = state.active_locale_untracked();
    let expanded_calls_sig: Signal<BTreeSet<String>> = state.get_expanded_call_ids();
    let init_expanded: bool = expanded_calls_sig
        .try_with_ref_untracked(|set: &BTreeSet<String>| set.contains(record.get_id().as_str()))
        .unwrap_or(false);
    let card_expanded_sig: Signal<bool> = Signal::new(init_expanded);
    let call_status: AgentCallStatus = record.get_status();
    let card_radius: f32 = if in_tree { 0.0 } else { geo.get_radius_md() };
    let status_icon_style: Style = style! {
        Width::Size(Length::Number(CHAT_CALL_STATUS_ICON_PX))
        Height::Size(Length::Number(CHAT_CALL_STATUS_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_status = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        draw_call_status_indicator(call_status, bounds, dl, cur_pal);
    };
    let cat_icon_style: Style = style! {
        Width::Size(Length::Number(CHAT_CALL_CATEGORY_ICON_PX))
        Height::Size(Length::Number(CHAT_CALL_CATEGORY_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let icon_record: AgentCallRecord = record.clone();
    let paint_cat_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        draw_call_category_micro_icon(&icon_record, bounds, dl, cur_pal.get_muted_foreground());
    };
    let (verb_text, detail_text): (String, String) =
        split_call_verb_and_detail_localized(record, card_loc);
    let has_detail: bool = !detail_text.is_empty();
    let verb_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(if has_detail { FlexFactor::None } else { FlexFactor::One })
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Width::Max(if has_detail {
            Length::Percent(CHAT_CALL_VERB_MAX_WIDTH_PCT)
        } else {
            Length::Percent(100.0)
        })
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let detail_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(11.5))
        Text::Color(pal.get_muted_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let latency_text: String = if record.get_status().is_terminal() {
        format_compact_duration_ms(record.get_duration_ms())
    } else {
        t(card_loc, I18N_KEY_CHAT_STREAMING_LIVE).to_string()
    };
    let latency_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(10.5))
        Text::Color(pal.get_muted_foreground())
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let ghost_idle: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, false, false);
    let ghost_hov: SurfaceColors =
        pal.interaction_colors(InteractionRole::GhostSurface, false, true, false);
    let copy_btn_style: Style = style! {
        Width::Size(Length::Number(CHAT_CALL_QUICK_COPY_BTN_PX))
        Height::Size(Length::Number(CHAT_CALL_QUICK_COPY_BTN_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Background(ghost_idle.get_bg())
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Interact::Cursor(CursorIcon::Pointer)
        Interact::StopEvent(Toggle::On)
        Flex::Shrink(FlexFactor::None)
    };
    let copy_btn_hover: PaintStyle = style! {
        Paint::Background(ghost_hov.get_bg())
        Paint::Radius(Length::Number(geo.get_radius_sm()))
    }
    .get_paint();
    let copy_icon_style: Style = style! {
        Width::Size(Length::Number(11.0))
        Height::Size(Length::Number(11.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_copy_ic = move |bounds: Rect, dl: &mut DisplayList| {
        let col: Color = UiThemeState::live_tokens_untracked(tokens)
            .get_palette()
            .get_muted_foreground();
        draw_exquisite_icon_by_key(ICON_KEY_COPY, bounds, dl, col);
    };
    let quick_copy_payload: String = if !record.get_output_text().trim().is_empty() {
        record.get_output_text().trim().to_string()
    } else if !record.get_arguments_json().trim().is_empty() {
        record.get_arguments_json().trim().to_string()
    } else {
        format_call_record_display_target(record)
    };
    let st_quick_copy: AgentClientState = state.clone();
    let copy_btn: NodeId = view! {
        row {
            style: copy_btn_style
            role: A11yRole::Button
            a11y_label: t(card_loc, I18N_KEY_CHAT_CALL_A11Y_COPY_QUICK).to_string()
            on_click: move |_: &Event| {
                let copy_loc: AppLocale = st_quick_copy.active_locale_untracked();
                handle_chat_copy_snippet(
                    &st_quick_copy,
                    &quick_copy_payload,
                    t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_CALL),
                );
            }
            canvas {
                style: copy_icon_style
                painter: paint_copy_ic
            }
        }
    };
    let chev_style: Style = style! {
        Width::Size(Length::Number(12.0))
        Height::Size(Length::Number(12.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
        let mapped: Color = UiThemeState::live_tokens_untracked(tokens)
            .get_palette()
            .get_muted_foreground();
        let chev_key: &'static str = if card_expanded_sig.get_untracked() {
            ICON_KEY_CHEVRON_DOWN
        } else {
            ICON_KEY_CHEVRON_RIGHT
        };
        draw_exquisite_icon_by_key(chev_key, bounds, dl, mapped);
    };
    let target_label: String = format_call_record_display_target(record);
    let cat_text: String =
        I18nLabels::agent_call_category_badge(card_loc, record.get_category()).to_string();
    let st_text: String =
        I18nLabels::agent_call_status_badge(card_loc, record.get_status()).to_string();
    let toggle_a11y: String = format!(
        "{cat_text} {} {verb_text} {detail_text} {target_label} {st_text}",
        record.get_name()
    );
    let rec_id_toggle: String = record.get_id().clone();
    let rec_id_watch: String = record.get_id().clone();
    let st_toggle: AgentClientState = state.clone();
    let on_toggle = move |_: &Event| {
        st_toggle.toggle_call_record_expanded(&rec_id_toggle);
    };
    let header_pad: Edges = if in_tree {
        Edges::new(6.0, 10.0, 6.0, 10.0)
    } else {
        Edges::new(7.0, 10.0, 7.0, 10.0)
    };
    let header_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::NoWrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(7.0))
        Space::Padding(header_pad)
        Paint::Background(ghost_idle.get_bg())
        Paint::Radius(Length::Number(card_radius))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let mut chev_node: NodeId = NodeId::default();
    let detail_node_opt: Option<NodeId> = if has_detail {
        Some(view! {
            text {
                style: detail_style
                { detail_text }
            }
        })
    } else {
        None
    };
    let header_row: NodeId = view! {
        row {
            style: header_style
            role: A11yRole::Button
            a11y_label: toggle_a11y
            on_click: on_toggle
            canvas {
                style: status_icon_style
                painter: paint_status
            }
            canvas {
                style: cat_icon_style
                painter: paint_cat_icon
            }
            text {
                style: verb_style
                { verb_text }
            }
            if let Some(detail_node) = detail_node_opt {
                { detail_node }
            }
            text {
                style: latency_style
                { latency_text }
            }
            { copy_btn }
            canvas {
                node_ref: chev_node
                style: chev_style
                painter: paint_chev
            }
        }
    };
    let header_hover: PaintStyle = style! {
        Paint::Background(ghost_hov.get_bg())
        Paint::Radius(Length::Number(card_radius))
    }
    .get_paint();
    let outcome_preview_opt: Option<NodeId> =
        extract_call_record_outcome_preview(record).map(|preview_line: String| {
            let outcome_fg: Color = match call_status {
                AgentCallStatus::Failed => {
                    pal.readable_foreground_with(pal.get_destructive(), pal.get_card())
                }
                AgentCallStatus::AwaitingApproval => {
                    pal.readable_foreground_with(pal.get_warning(), pal.get_card())
                }
                _ => pal.get_muted_foreground(),
            };
            let title_start_pad: f32 =
                10.0 + CHAT_CALL_STATUS_ICON_PX + 7.0 + CHAT_CALL_CATEGORY_ICON_PX + 7.0;
            let preview_wrap_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Space::Padding(Edges::new(0.0, 10.0, 6.0, title_start_pad))
                Flex::Shrink(FlexFactor::None)
            };
            let preview_text_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(11.0))
                Text::Color(outcome_fg)
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Text::SelectMode(TextSelectMode::SelectAndCopy)
            };
            view! {
                row {
                    style: preview_wrap_style
                    text {
                        style: preview_text_style
                        { preview_line }
                    }
                }
            }
        });
    let owned_record: AgentCallRecord = record.clone();
    let st_detail: AgentClientState = state.clone();
    let build_call_detail = move || -> Vec<NodeId> {
        if !card_expanded_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let detail_node: NodeId =
            mount_structured_call_inspector(&owned_record, &st_detail, live_tok);
        mark_chat_nodes_theme_owned(&[detail_node]);
        vec![detail_node]
    };
    let detail_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
        if init_expanded { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let detail_host: NodeId = view! {
        column {
            style: detail_host_style
            bind_children: build_call_detail
        }
    };
    let semantic_rail_color_opt: Option<Color> = match call_status {
        AgentCallStatus::Running => Some(pal.get_primary()),
        AgentCallStatus::AwaitingApproval => Some(pal.get_warning()),
        AgentCallStatus::Failed => Some(pal.get_destructive()),
        AgentCallStatus::Succeeded | AgentCallStatus::Cancelled => None,
    };
    let content_col_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(0.0))
    };
    let card_style: Style = if in_tree {
        style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(0.0))
            Paint::Background(COLOR_TRANSPARENT)
            Flex::Shrink(FlexFactor::None)
        }
    } else {
        style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(0.0))
            Paint::Background(pal.get_card())
            Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
            Paint::Radius(Length::Number(card_radius))
            Layout::Overflow(Overflow::Hidden)
            Flex::Shrink(FlexFactor::None)
        }
    };
    let rail_node_opt: Option<NodeId> = semantic_rail_color_opt.map(|rail_col: Color| {
        let rail_style: Style = style! {
            Width::Size(Length::Number(CHAT_CALL_STATUS_RAIL_W_PX))
            Paint::Background(rail_col)
            Flex::Shrink(FlexFactor::None)
        };
        view! {
            view {
                style: rail_style
            }
        }
    });
    let card_node: NodeId = view! {
        row {
            style: card_style
            if let Some(rail_node) = rail_node_opt {
                { rail_node }
            }
            column {
                style: content_col_style
                { header_row }
                if let Some(preview_node) = outcome_preview_opt {
                    { preview_node }
                }
                { detail_host }
            }
        }
    };
    let ctx: Context = Context::current();
    let h_scene: WeakSceneHandle = ctx.get_scene().downgrade();
    let (card_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let now_exp: bool = expanded_calls_sig
                .with(|set: &BTreeSet<String>| set.contains(rec_id_watch.as_str()))
                .unwrap_or(false);
            let _: bool = card_expanded_sig.set_if_changed(now_exp);
        });
        Effect::new(move || {
            let is_exp: bool = card_expanded_sig.get();
            let disp: Display = if is_exp { Display::Flex } else { Display::None };
            if let Some(strong) = h_scene.upgrade() {
                strong.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(detail_host) {
                            let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                            if layout.get_display() != disp {
                                let _: &mut LayoutStyle = layout.set_display(disp);
                                let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                                tree.mark_dirty(detail_host, dirty_all);
                                tree.mark_dirty(card_node, dirty_all);
                            }
                        }
                        tree.mark_dirty(chev_node, DIRTY_PAINT);
                    },
                    (),
                );
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(header_row) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
                let _: &mut SceneNode = node.set_hover_style(Some(header_hover));
            }
            if let Some(node) = tree.get_node_mut(copy_btn) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
                let _: &mut SceneNode = node.set_hover_style(Some(copy_btn_hover));
            }
            tree.attach_scope(card_node, card_scope);
        },
        (),
    );
    card_node
}

/// Mounts a per-card reactive collapsible model thinking / reasoning card updated in place on streaming deltas without remounting sibling message bubbles.
///
/// # Arguments
///
/// - `Signal<String>` - Reactive live streaming or persisted model reasoning text signal.
/// - `bool` - `true` while reasoning deltas are actively streaming.
/// - `bool` - Initial expanded state when mounted.
/// - `Option<(String, Signal<BTreeSet<String>>)>` - Optional persistent toggle key and tracking set updated untracked on toggle.
/// - `&AgentClientState` - Shared reactive client state for clipboard logging.
/// - `ThemeTokens` - Active live design tokens.
/// - `Option<(String, ReasoningScrollMap)>` - Per-message scroll restoration state.
///
/// # Returns
///
/// - `NodeId` - Mounted collapsible reasoning card handle.
#[must_use]
fn mount_reasoning_card(
    reasoning_sig: Signal<String>,
    is_live: bool,
    initial_expanded: bool,
    toggle_state: Option<(String, Signal<BTreeSet<String>>)>,
    state: &AgentClientState,
    tokens: ThemeTokens,
    scroll_state: Option<(String, ReasoningScrollMap)>,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let reason_loc: AppLocale = state.active_locale_untracked();
    let reason_locale_sig: Signal<AppLocale> = state.get_active_locale();
    let card_radius: f32 = geo.get_radius_md();
    let local_expanded_sig: Signal<bool> = Signal::new(initial_expanded);
    let init_text: String = reasoning_sig.get_untracked();
    let char_count: usize = init_text.chars().count();
    let spark_style: Style = style! {
        Width::Size(Length::Number(CHAT_CALL_STATUS_ICON_PX))
        Height::Size(Length::Number(CHAT_CALL_STATUS_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_spark = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        if is_live {
            draw_call_status_indicator(AgentCallStatus::Running, bounds, dl, cur_pal);
        } else {
            draw_app_icon_glyph(
                AppIconGlyph::Sparkles,
                bounds,
                dl,
                cur_pal.get_muted_foreground(),
            );
        }
    };
    let chev_style: Style = style! {
        Width::Size(Length::Number(12.0))
        Height::Size(Length::Number(12.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
        let mapped: Color = UiThemeState::live_tokens_untracked(tokens)
            .get_palette()
            .get_muted_foreground();
        let chev_key: &'static str = if local_expanded_sig.get_untracked() {
            ICON_KEY_CHEVRON_DOWN
        } else {
            ICON_KEY_CHEVRON_RIGHT
        };
        draw_exquisite_icon_by_key(chev_key, bounds, dl, mapped);
    };
    let live_badge_lbl: &str = t(reason_loc, I18N_KEY_COMMON_THINKING);
    let reason_title_lbl: &str = t(reason_loc, I18N_KEY_CHAT_REASONING_TITLE);
    let chars_suffix: &str = t(reason_loc, I18N_KEY_CHAT_REASONING_CHARS_SUFFIX);
    let title_node: NodeId = if is_live {
        let badge_bg: Color =
            ThemeTokens::blend_over(pal.get_primary().with_alpha(28), pal.get_card());
        let badge_fg: Color = pal.readable_foreground_with(pal.get_primary(), badge_bg);
        let badge_style: Style = style! {
            Width::Size(Length::FitContent)
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(badge_fg)
            Paint::Background(badge_bg)
            Paint::Radius(Length::Number(RADIUS_PILL))
            Space::Padding(Edges::new(2.0, 7.0, 2.0, 7.0))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        view! {
            text {
                style: badge_style
                { live_badge_lbl }
            }
        }
    } else {
        let title_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(pal.get_foreground())
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        view! {
            text {
                style: title_style
                { reason_title_lbl }
            }
        }
    };
    let summary_text: String = format!("· {char_count} {chars_suffix}");
    let summary_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(11.0))
        Text::Color(pal.get_muted_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let toggle_a11y: String = if is_live {
        format!("{live_badge_lbl} {summary_text}")
    } else {
        format!("{reason_title_lbl} {summary_text}")
    };
    let header_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Height::Size(Length::Number(CHAT_INSPECTOR_MINI_CHIP_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::new(0.0, 8.0, 0.0, 8.0))
        Paint::Background(COLOR_TRANSPARENT)
        Paint::Radius(Length::Number(card_radius))
        Interact::Cursor(CursorIcon::Pointer)
    };
    let on_toggle = move |_: &Event| {
        let next_exp: bool = !local_expanded_sig.get_untracked();
        let _: bool = local_expanded_sig.set_if_changed(next_exp);
        if let Some((ref key, set_sig)) = toggle_state {
            let mut next_set: BTreeSet<String> = set_sig.get_untracked();
            if is_live {
                if !next_set.remove(key) {
                    let _: bool = next_set.insert(key.clone());
                }
            } else if next_exp {
                let _: bool = next_set.insert(key.clone());
            } else {
                let _: bool = next_set.remove(key);
            }
            let _: bool = set_sig.set(next_set);
        }
    };
    let mut summary_node: NodeId = NodeId::default();
    let mut chev_node: NodeId = NodeId::default();
    let header_row: NodeId = view! {
        row {
            style: header_style
            role: A11yRole::Button
            a11y_label: toggle_a11y
            on_click: on_toggle
            canvas {
                style: spark_style
                painter: paint_spark
            }
            { title_node }
            text {
                node_ref: summary_node
                style: summary_style
                { summary_text }
            }
            canvas {
                node_ref: chev_node
                style: chev_style
                painter: paint_chev
            }
        }
    };
    let header_hover: PaintStyle = style! {
        Paint::Background(pal.get_muted())
        Paint::Radius(Length::Number(card_radius))
    }
    .get_paint();
    let st_copy: AgentClientState = state.clone();
    let copy_btn: NodeId = mount_inspector_mini_chip(
        Some(ICON_KEY_COPY),
        t(reason_loc, I18N_KEY_CHAT_BTN_COPY),
        t(reason_loc, I18N_KEY_CHAT_A11Y_REASONING_COPY),
        false,
        tokens,
        move |_: &Event| {
            let payload: String = reasoning_sig.get_untracked().trim().to_string();
            let copy_loc: AppLocale = st_copy.active_locale_untracked();
            let _: bool = Context::current().copy_to_clipboard(&payload);
            st_copy.push_log(
                LogLevel::Info,
                CHAT_LOG_SRC_COPY,
                t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_REASONING).to_string(),
            );
        },
    );
    let copy_wrap_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
        if initial_expanded { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let copy_wrap: NodeId = view! {
        row {
            style: copy_wrap_style
            { copy_btn }
        }
    };
    let header_bar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(4.0, if initial_expanded { 8.0 } else { 4.0 }, 4.0, 4.0))
        Flex::Shrink(FlexFactor::None)
    };
    let header_bar: NodeId = view! {
        row {
            style: header_bar_style
            { header_row }
            { copy_wrap }
        }
    };
    let body_text_cell: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let body_text_for_build: Rc<Cell<Option<NodeId>>> = Rc::clone(&body_text_cell);
    let scroll_node_cell: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let scroll_node_for_build: Rc<Cell<Option<NodeId>>> = Rc::clone(&scroll_node_cell);
    let scroll_for_build: Option<(String, ReasoningScrollMap)> = scroll_state.clone();
    let build_reasoning_body = move || -> Vec<NodeId> {
        if !local_expanded_sig.get() {
            body_text_for_build.set(None);
            scroll_node_for_build.set(None);
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let well_bg: Color = ThemeTokens::blend_over(lp.get_muted().with_alpha(150), lp.get_card());
        let well_fg: Color = lp.readable_foreground_with(lp.get_foreground(), well_bg);
        let body_copy: String = reasoning_sig.get_untracked().trim().to_string();
        let reasoning_text_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Max(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::LineHeight(LineHeight::Number(1.45))
            Text::Color(well_fg)
            Text::Overflow(TextOverflow::Wrap)
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        let scroll_inner_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::new(8.0, 10.0, 8.0, 10.0))
            Flex::Shrink(FlexFactor::None)
        };
        let scroll_well_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Max(Length::Number(CHAT_REASONING_MAX_HEIGHT_PX))
            Flex::Direction(FlexDirection::Column)
            Paint::Background(well_bg)
            Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
            Paint::Radius(Length::Number(lg.get_radius_sm()))
            Layout::Overflow(Overflow::Scroll)
            Flex::Shrink(FlexFactor::None)
        };
        let body_wrap_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::new(2.0, 10.0, 10.0, 10.0))
            Flex::Shrink(FlexFactor::None)
        };
        let mut reasoning_scroll_node: NodeId = NodeId::default();
        let mut reasoning_text_node: NodeId = NodeId::default();
        let body_node: NodeId = view! {
            column {
                style: body_wrap_style
                scroll {
                    node_ref: reasoning_scroll_node
                    style: scroll_well_style
                    column {
                        style: scroll_inner_style
                        text {
                            node_ref: reasoning_text_node
                            style: reasoning_text_style
                            { body_copy }
                        }
                    }
                }
            }
        };
        body_text_for_build.set(Some(reasoning_text_node));
        scroll_node_for_build.set(Some(reasoning_scroll_node));
        if let Some((ref scroll_key, ref scroll_map)) = scroll_for_build {
            let saved_pt_opt: Option<Point> = scroll_map.try_borrow().ok().and_then(
                |map: Ref<'_, BTreeMap<String, (NodeId, Point)>>| {
                    map.get(scroll_key).map(|(_, pt): &(NodeId, Point)| *pt)
                },
            );
            let mut ctx_s: Context = Context::current();
            if let Some(saved_pt) = saved_pt_opt
                && (saved_pt.get_x() > 0.0 || saved_pt.get_y() > 0.0)
            {
                ctx_s.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(reasoning_scroll_node, saved_pt);
                    },
                    (),
                );
            }
            let initial_pt: Point = saved_pt_opt.unwrap_or_default();
            if let Ok(mut map) = scroll_map.try_borrow_mut() {
                let _: Option<(NodeId, Point)> =
                    map.insert(scroll_key.clone(), (reasoning_scroll_node, initial_pt));
            }
            let scene_for_scroll: SceneHandle = ctx_s.get_scene().clone();
            let map_for_scroll: ReasoningScrollMap = Rc::clone(scroll_map);
            let key_for_scroll: String = scroll_key.clone();
            ctx_s.on_scroll(reasoning_scroll_node, move |_: &Event| {
                let cur_pt: Point = scene_for_scroll.with_read(
                    |tree: &SceneTree| {
                        tree.get_node(reasoning_scroll_node)
                            .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                            .unwrap_or_default()
                    },
                    Point::default(),
                );
                if let Ok(mut map) = map_for_scroll.try_borrow_mut() {
                    let _: Option<(NodeId, Point)> =
                        map.insert(key_for_scroll.clone(), (reasoning_scroll_node, cur_pt));
                }
            });
        }
        mark_chat_nodes_theme_owned(&[body_node]);
        vec![body_node]
    };
    let body_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
        if initial_expanded { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let body_host: NodeId = view! {
        column {
            style: body_host_style
            bind_children: build_reasoning_body
        }
    };
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(0.0))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(card_radius))
        Flex::Shrink(FlexFactor::None)
    };
    let card_node: NodeId = view! {
        column {
            style: card_style
            { header_bar }
            { body_host }
        }
    };
    let ctx: Context = Context::current();
    let h_vis: SceneHandle = ctx.get_scene().clone();
    let h_txt: SceneHandle = ctx.get_scene().clone();
    let body_text_for_eff: Rc<Cell<Option<NodeId>>> = Rc::clone(&body_text_cell);
    let scroll_node_for_eff: Rc<Cell<Option<NodeId>>> = Rc::clone(&scroll_node_cell);
    let (card_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let is_exp: bool = local_expanded_sig.get();
            let disp: Display = if is_exp { Display::Flex } else { Display::None };
            let next_pad: Edges = Edges::new(4.0, if is_exp { 8.0 } else { 4.0 }, 4.0, 4.0);
            h_vis.with_write(
                |tree: &mut SceneTree| {
                    let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                    if let Some(node) = tree.get_node_mut(copy_wrap) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_display() != disp {
                            let _: &mut LayoutStyle = layout.set_display(disp);
                            tree.mark_dirty(copy_wrap, dirty_all);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(header_bar) {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                        tree.mark_dirty(header_bar, dirty_all);
                    }
                    if let Some(node) = tree.get_node_mut(body_host) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_display() != disp {
                            let _: &mut LayoutStyle = layout.set_display(disp);
                            tree.mark_dirty(body_host, dirty_all);
                            tree.mark_dirty(card_node, dirty_all);
                        }
                    }
                    tree.mark_dirty(chev_node, DIRTY_PAINT);
                },
                (),
            );
        });
        Effect::new(move || {
            let live_text: String = reasoning_sig.get();
            let cur_chars_suffix: &str = t(
                reason_locale_sig.get(),
                I18N_KEY_CHAT_REASONING_CHARS_SUFFIX,
            );
            let count_now: usize = live_text.chars().count();
            let next_sum: String = format!("· {count_now} {cur_chars_suffix}");
            let trimmed_body: String = live_text.trim().to_string();
            let body_nid_opt: Option<NodeId> = body_text_for_eff.get();
            let scroll_nid_opt: Option<NodeId> = scroll_node_for_eff.get();
            h_txt.with_write(
                |tree: &mut SceneTree| {
                    if let Some(snode) = tree.get_node_mut(summary_node) {
                        let _: &mut SceneNode = snode.set_kind(NodeKind::Text(next_sum));
                        let dirty: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                        tree.mark_dirty(summary_node, dirty | DIRTY_PAINT);
                    }
                    if let Some(bnid) = body_nid_opt
                        && let Some(bnode) = tree.get_node_mut(bnid)
                    {
                        let _: &mut SceneNode = bnode.set_kind(NodeKind::Text(trimmed_body));
                        let dirty: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                        tree.mark_dirty(bnid, dirty | DIRTY_PAINT);
                    }
                    if let Some(snid) = scroll_nid_opt
                        && let Some(snode) = tree.get_node(snid)
                    {
                        let lb: LayoutBox = snode.get_layout_box();
                        let cur_y: f32 = lb.get_scroll_offset().get_y();
                        let vp_h: f32 = lb.get_content_bounds().get_height();
                        let content_h: f32 = lb.get_content_size().get_height();
                        let max_y: f32 = (content_h - vp_h).max(0.0);
                        if max_y > 0.0 && (cur_y <= 2.0 || cur_y + vp_h >= content_h - 48.0) {
                            tree.set_scroll_offset(snid, Point::new(0.0, max_y));
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(header_row) {
                let _: &mut SceneNode = node.set_hover_style(Some(header_hover));
            }
            tree.attach_scope(card_node, card_scope);
        },
        (),
    );
    card_node
}

/// Mounts a sleek compact `Working…` indicator pill displayed only while streaming before any reasoning, tool calls, or reply text arrive.
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale for the working indicator label.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted compact streaming indicator handle.
#[must_use]
fn mount_streaming_working_indicator(locale: AppLocale, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let dot_style: Style = style! {
        Width::Size(Length::Number(7.0))
        Height::Size(Length::Number(7.0))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Paint::Background(pal.get_primary())
        Flex::Shrink(FlexFactor::None)
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_muted_foreground())
        Flex::Shrink(FlexFactor::None)
    };
    let row_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::new(5.0, 10.0, 5.0, 10.0))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        row {
            style: row_style
            view {
                style: dot_style
            }
            text {
                style: lbl_style
                { t(locale, I18N_KEY_CHAT_STREAMING_WORKING) }
            }
        }
    }
}

/// Resolves the per-message token consumption caption, preferring provider-reported usage and falling back to a compact text token estimate so every message displays token consumption.
///
/// # Arguments
///
/// - `&ChatMessageData` - Persisted chat message record.
/// - `&str` - Rendered markdown fallback when `msg.get_content()` is empty.
///
/// # Returns
///
/// - `String` - Non-empty formatted token consumption caption, or empty string when message text is blank.
#[must_use]
pub(crate) fn resolve_message_token_usage_label(
    msg: &ChatMessageData,
    fallback_markdown: &str,
) -> String {
    let recorded: &str = msg.get_token_usage().trim();
    if !recorded.is_empty() {
        return recorded.to_string();
    }
    let source: &str = if msg.get_content().trim().is_empty() {
        fallback_markdown
    } else {
        msg.get_content().as_str()
    };
    let est: u64 = AgentClientState::estimate_text_tokens(source);
    if est > 0 {
        format!(
            "~{}{CHAT_MSG_TOKEN_USAGE_SUFFIX}",
            AgentClientState::format_compact_tokens(est)
        )
    } else {
        String::new()
    }
}

/// Mounts a hover-revealed per-message action bar below a chat message bubble with Copy, optional Read Aloud / Regenerate actions (for assistant replies), and a trailing token consumption readout.
///
/// # Arguments
///
/// - `NodeId` - Parent `EuvChatMessage` root receiving hover enter/leave tracking.
/// - `ChatRole` - Participant role controlling alignment and assistant-only action buttons.
/// - `String` - Unique message identifier tracked by `speaking_message_id` and `regenerate_message`.
/// - `String` - Message text copied or spoken aloud on click.
/// - `String` - Per-message token consumption label rendered after the action buttons.
/// - `(bool, bool)` - Flags `(is_compact, allow_regenerate)`.
/// - `(&AgentClientState, ThemeTokens)` - Shared reactive client state and live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted hover-revealed message action bar handle.
#[must_use]
fn mount_chat_message_action_bar(
    hover_host: NodeId,
    role: ChatRole,
    message_id: String,
    spoken_text: String,
    token_label: String,
    flags: (bool, bool),
    runtime: (&AgentClientState, ThemeTokens),
) -> NodeId {
    let (is_compact, allow_regenerate): (bool, bool) = flags;
    let (state, tokens): (&AgentClientState, ThemeTokens) = runtime;
    let is_user: bool = role == ChatRole::User;
    let is_assistant: bool = role == ChatRole::Assistant;
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let init_pal: ThemePalette = init_tok.get_palette();
    let init_geo: ThemeGeometry = init_tok.get_geometry();
    let speaking_sig: Signal<bool> = state.get_voice_is_speaking();
    let speaking_id_sig: Signal<Option<String>> = state.get_speaking_message_id();
    let init_active: bool = is_assistant
        && speaking_sig.get_untracked()
        && speaking_id_sig
            .try_with_ref_untracked(|cur: &Option<String>| {
                cur.as_deref() == Some(message_id.as_str())
            })
            .unwrap_or(false);
    let active_sig: Signal<bool> = Signal::new(init_active);
    let hovered_sig: Signal<bool> = Signal::new(false);
    let init_surf_idle: SurfaceColors =
        init_pal.interaction_colors(InteractionRole::GhostSurface, init_active, false, false);
    let init_surf_hov: SurfaceColors =
        init_pal.interaction_colors(InteractionRole::GhostSurface, init_active, true, false);
    let init_bg: Color = if init_active {
        ThemeTokens::blend_over(init_pal.get_primary().with_alpha(26), init_pal.get_card())
    } else {
        init_surf_idle.get_bg()
    };
    let init_fg: Color = if init_active {
        init_pal.get_primary()
    } else {
        init_pal.get_muted_foreground()
    };
    let init_hov: Color = if init_active {
        init_bg
    } else {
        init_surf_hov.get_bg()
    };
    let btn_h: f32 = if is_compact {
        CHAT_MSG_ACTION_HEIGHT_MOBILE_PX
    } else {
        CHAT_MSG_ACTION_HEIGHT_DESKTOP_PX
    };
    let icon_px: f32 = 13.0;
    let pad_x: f32 = if is_compact { 8.0 } else { 7.0 };
    let btn_radius: f32 = init_geo.get_radius_md();
    let bar_loc: AppLocale = state.active_locale_untracked();
    let ghost_idle: SurfaceColors =
        init_pal.interaction_colors(InteractionRole::GhostSurface, false, false, false);
    let ghost_hov: SurfaceColors =
        init_pal.interaction_colors(InteractionRole::GhostSurface, false, true, false);
    let copy_bg: Color = ghost_idle.get_bg();
    let copy_fg: Color = init_pal.get_muted_foreground();
    let copy_hov: Color = ghost_hov.get_bg();
    let copy_icon_style: Style = style! {
        Width::Size(Length::Number(icon_px))
        Height::Size(Length::Number(icon_px))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_copy_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        draw_exquisite_icon_by_key(ICON_KEY_COPY, bounds, dl, cur_pal.get_muted_foreground());
    };
    let copy_lbl_style: Style = style! {
        Text::Size(Length::Number(11.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(copy_fg)
        Text::Overflow(TextOverflow::Clip)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let copy_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(btn_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(0.0, pad_x, 0.0, pad_x))
        Paint::Background(copy_bg)
        Paint::Radius(Length::Number(btn_radius))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let st_copy_btn: AgentClientState = state.clone();
    let txt_copy_btn: String = spoken_text.clone();
    let copy_btn: NodeId = view! {
        row {
            style: copy_btn_style
            role: A11yRole::Button
            a11y_label: t(bar_loc, I18N_KEY_CHAT_BTN_COPY).to_string()
            on_click: move |_: &Event| {
                let copy_loc: AppLocale = st_copy_btn.active_locale_untracked();
                handle_chat_copy_snippet(
                    &st_copy_btn,
                    &txt_copy_btn,
                    t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_MD),
                );
            }
            canvas {
                style: copy_icon_style
                painter: paint_copy_icon
            }
            text {
                style: copy_lbl_style
                { t(bar_loc, I18N_KEY_CHAT_BTN_COPY) }
            }
        }
    };
    let mut read_nodes_opt: Option<(NodeId, NodeId, NodeId)> = None;
    let mut regen_btn_opt: Option<NodeId> = None;
    if is_assistant {
        let icon_style: Style = style! {
            Width::Size(Length::Number(icon_px))
            Height::Size(Length::Number(icon_px))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
            let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
            let is_act: bool = active_sig.get_untracked();
            let fg: Color = if is_act {
                cur_pal.get_primary()
            } else {
                cur_pal.get_muted_foreground()
            };
            let key: &'static str = if is_act {
                ICON_KEY_VOLUME_OFF
            } else {
                ICON_KEY_VOLUME
            };
            draw_exquisite_icon_by_key(key, bounds, dl, fg);
        };
        let lbl_style: Style = style! {
            Text::Size(Length::Number(11.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(init_fg)
            Text::Overflow(TextOverflow::Clip)
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        let btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Height::Size(Length::Number(btn_h))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Gap(Length::Number(4.0))
            Space::Padding(Edges::new(0.0, pad_x, 0.0, pad_x))
            Paint::Background(init_bg)
            Paint::Radius(Length::Number(btn_radius))
            Flex::Shrink(FlexFactor::None)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let init_label: &str = if init_active {
            t(bar_loc, I18N_KEY_CHAT_BTN_STOP_READING)
        } else {
            t(bar_loc, I18N_KEY_CHAT_BTN_READ_ALOUD)
        };
        let init_a11y: &str = if init_active {
            t(bar_loc, I18N_KEY_CHAT_A11Y_MSG_STOP_READING)
        } else {
            t(bar_loc, I18N_KEY_CHAT_A11Y_MSG_READ_ALOUD)
        };
        let st_click: AgentClientState = state.clone();
        let mid_click: String = message_id.clone();
        let txt_click: String = spoken_text;
        let mut icon_node: NodeId = NodeId::default();
        let mut lbl_node: NodeId = NodeId::default();
        let read_btn: NodeId = view! {
            row {
                style: btn_style
                role: A11yRole::Button
                a11y_label: init_a11y.to_string()
                on_click: move |_: &Event| {
                    st_click.toggle_speak_message(&mid_click, &txt_click);
                }
                canvas {
                    node_ref: icon_node
                    style: icon_style
                    painter: paint_icon
                }
                text {
                    node_ref: lbl_node
                    style: lbl_style
                    { init_label }
                }
            }
        };
        read_nodes_opt = Some((read_btn, icon_node, lbl_node));
        if allow_regenerate {
            let st_regen_btn: AgentClientState = state.clone();
            let mid_regen: String = message_id.clone();
            let paint_regen_icon = move |bounds: Rect, dl: &mut DisplayList| {
                let cur_pal: ThemePalette =
                    UiThemeState::live_tokens_untracked(tokens).get_palette();
                draw_exquisite_icon_by_key(
                    ICON_KEY_REFRESH,
                    bounds,
                    dl,
                    cur_pal.get_muted_foreground(),
                );
            };
            regen_btn_opt = Some(view! {
                row {
                    style: copy_btn_style
                    role: A11yRole::Button
                    a11y_label: t(bar_loc, I18N_KEY_CHAT_A11Y_MSG_REGEN).to_string()
                    on_click: move |_: &Event| {
                        let _: bool = st_regen_btn.regenerate_message(&mid_regen);
                    }
                    canvas {
                        style: copy_icon_style
                        painter: paint_regen_icon
                    }
                    text {
                        style: copy_lbl_style
                        { t(bar_loc, I18N_KEY_CHAT_BTN_REGENERATE) }
                    }
                }
            });
        }
    }
    let token_node_opt: Option<NodeId> = if !token_label.trim().is_empty() {
        let token_a11y: String = format!("{CHAT_MSG_TOKEN_USAGE_A11Y_PREFIX}{token_label}");
        let token_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.0))
            Text::Color(copy_fg)
            Text::Overflow(TextOverflow::Clip)
            Space::Padding(Edges::new(0.0, 4.0, 0.0, 4.0))
            Flex::Shrink(FlexFactor::None)
            Interact::PointerEvents(PointerEvents::None)
        };
        Some(view! {
            text {
                style: token_style
                role: A11yRole::Text
                a11y_label: token_a11y
                { token_label }
            }
        })
    } else {
        None
    };
    let bar_root_w: f32 = Context::current()
        .get_scene()
        .with_read(current_scene_root_width, 0.0);
    let (bar_left_gutter, bar_right_gutter): (f32, f32) =
        chat_message_horizontal_gutters(bar_root_w, is_user);
    let init_bar_opacity: Opacity = if init_active {
        Opacity::Opaque
    } else {
        Opacity::Transparent
    };
    let init_bar_pe: PointerEvents = if init_active {
        PointerEvents::Auto
    } else {
        PointerEvents::None
    };
    let bar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(if is_user { JustifyContent::End } else { JustifyContent::Start })
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(0.0, bar_right_gutter, 0.0, bar_left_gutter))
        Flex::Shrink(FlexFactor::None)
        Paint::Opacity(init_bar_opacity)
        Interact::PointerEvents(init_bar_pe)
    };
    let bar_node: NodeId = view! {
        row {
            style: bar_style
            role: A11yRole::Group
            a11y_label: CHAT_MSG_ACTION_BAR_A11Y.to_string()
            { copy_btn }
        }
    };
    let mut ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some((read_btn, _, _)) = read_nodes_opt {
                tree.append_child(bar_node, read_btn);
            }
            if let Some(regen_btn) = regen_btn_opt {
                tree.append_child(bar_node, regen_btn);
            }
            if let Some(token_node) = token_node_opt {
                tree.append_child(bar_node, token_node);
            }
        },
        (),
    );
    ctx.on_hover(hover_host, move |ev: &Event| match ev.get_kind() {
        EventKind::PointerEnter => {
            let _: bool = hovered_sig.set_if_changed(true);
        }
        EventKind::PointerLeave => {
            let _: bool = hovered_sig.set_if_changed(false);
        }
        _ => {}
    });
    let read_hover: PaintStyle = style! {
        Paint::Background(init_hov)
        Paint::Radius(Length::Number(btn_radius))
    }
    .get_paint();
    let copy_hover: PaintStyle = style! {
        Paint::Background(copy_hov)
        Paint::Radius(Length::Number(btn_radius))
    }
    .get_paint();
    let h_scene: SceneHandle = ctx.get_scene().clone();
    let mid_watch: String = message_id;
    let (bar_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let is_hovered: bool = hovered_sig.get();
            let is_this_speaking: bool = if is_assistant {
                let is_speaking_now: bool = speaking_sig.get();
                let cur_speaking_id: Option<String> = speaking_id_sig.get();
                is_speaking_now && cur_speaking_id.as_deref() == Some(mid_watch.as_str())
            } else {
                false
            };
            let _: bool = active_sig.set_if_changed(is_this_speaking);
            let show_bar: bool = is_hovered || is_this_speaking;
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let next_bar_opacity: f32 = if show_bar { 1.0 } else { 0.0 };
            let next_bar_pe: PointerEvents = if show_bar {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            };
            let muted_fg: Color = lp.get_muted_foreground();
            h_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(bar_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_opacity(next_bar_opacity)
                            .set_pointer_events(next_bar_pe);
                        tree.mark_dirty(bar_node, DIRTY_PAINT);
                    }
                    if let Some(token_node) = token_node_opt
                        && let Some(tnode) = tree.get_node_mut(token_node)
                    {
                        let _: &mut TextStyle =
                            tnode.get_mut_style().get_mut_text().set_color(muted_fg);
                        tree.mark_dirty(token_node, DIRTY_PAINT);
                    }
                    if let Some((read_btn, icon_node, lbl_node)) = read_nodes_opt {
                        let g_idle: SurfaceColors = lp.interaction_colors(
                            InteractionRole::GhostSurface,
                            is_this_speaking,
                            false,
                            false,
                        );
                        let g_hov: SurfaceColors = lp.interaction_colors(
                            InteractionRole::GhostSurface,
                            is_this_speaking,
                            true,
                            false,
                        );
                        let bg: Color = if is_this_speaking {
                            ThemeTokens::blend_over(lp.get_primary().with_alpha(26), lp.get_card())
                        } else {
                            g_idle.get_bg()
                        };
                        let fg: Color = if is_this_speaking {
                            lp.get_primary()
                        } else {
                            muted_fg
                        };
                        let hov: Color = if is_this_speaking { bg } else { g_hov.get_bg() };
                        let next_lbl: &str = if is_this_speaking {
                            t(bar_loc, I18N_KEY_CHAT_BTN_STOP_READING)
                        } else {
                            t(bar_loc, I18N_KEY_CHAT_BTN_READ_ALOUD)
                        };
                        let next_a11y: &str = if is_this_speaking {
                            t(bar_loc, I18N_KEY_CHAT_A11Y_MSG_STOP_READING)
                        } else {
                            t(bar_loc, I18N_KEY_CHAT_A11Y_MSG_READ_ALOUD)
                        };
                        let next_hover: PaintStyle = style! {
                            Paint::Background(hov)
                            Paint::Radius(Length::Number(lg.get_radius_md()))
                        }
                        .get_paint();
                        if let Some(node) = tree.get_node_mut(read_btn) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(bg));
                            let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                            if let Some(a11y) = node.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_label(next_a11y.to_string());
                            }
                            tree.mark_dirty(read_btn, DIRTY_PAINT);
                        }
                        if let Some(tnode) = tree.get_node_mut(lbl_node) {
                            let text_changed: bool = !matches!(
                                tnode.get_kind(),
                                NodeKind::Text(cur) if cur.as_str() == next_lbl
                            );
                            if text_changed {
                                let _: &mut SceneNode =
                                    tnode.set_kind(NodeKind::Text(next_lbl.to_string()));
                            }
                            let _: &mut TextStyle =
                                tnode.get_mut_style().get_mut_text().set_color(fg);
                            let dirty: u16 = if text_changed {
                                let dirty_tl: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                                dirty_tl | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(lbl_node, dirty);
                        }
                        tree.mark_dirty(icon_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some((read_btn, _, _)) = read_nodes_opt
                && let Some(node) = tree.get_node_mut(read_btn)
            {
                let _: &mut SceneNode = node.set_hover_style(Some(read_hover));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            if let Some(node) = tree.get_node_mut(copy_btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(copy_hover));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            if let Some(regen_btn) = regen_btn_opt
                && let Some(node) = tree.get_node_mut(regen_btn)
            {
                let _: &mut SceneNode = node.set_hover_style(Some(copy_hover));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            mark_chat_subtree_theme_owned(tree, bar_node);
            tree.attach_scope(bar_node, bar_scope);
        },
        (),
    );
    bar_node
}

/// Mounts the primary `EuvChatMessage` bubble for a persisted chat message (or the first non-empty prose segment of a multi-segment chronological timeline) with per-message Read Aloud controls on assistant replies.
///
/// # Arguments
///
/// - `&ChatMessageData` - Persisted chat message metadata.
/// - `&str` - Markdown content rendered inside this bubble.
/// - `bool` - Whether per-message token usage captions are enabled.
/// - `bool` - `true` on compact mobile viewports.
/// - `&AgentClientState` - Shared reactive client state for copy, read-aloud, and regenerate callbacks.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvChatMessage` root handle.
#[must_use]
fn mount_primary_chat_message_bubble(
    msg: &ChatMessageData,
    markdown: &str,
    show_msg_tokens: bool,
    is_compact: bool,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let clean_markdown: String = sanitize_chat_message_for_display(markdown, false);
    let content_sig: Signal<String> = Signal::new(clean_markdown.clone());
    let is_streaming_sig: Signal<bool> = Signal::new(msg.get_is_streaming());
    let usage_str: String = if show_msg_tokens {
        msg.get_token_usage().clone()
    } else {
        String::new()
    };
    let msg_item_style: Style = style! {
        Space::Gap(Length::Number(CHAT_MSG_HEADER_BUBBLE_GAP_PX))
        Flex::Shrink(FlexFactor::None)
    };
    let st_copy: AgentClientState = state.clone();
    let st_regen: AgentClientState = state.clone();
    let on_copy_msg = move |raw: &str| {
        let copy_loc: AppLocale = st_copy.active_locale_untracked();
        handle_chat_copy_snippet(&st_copy, raw, t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_MD));
    };
    let on_regen_msg = move |mid: &str| {
        let _: bool = st_regen.regenerate_message(mid);
    };
    let msg_loc: AppLocale = state.active_locale_untracked();
    let display_author: String = I18nLabels::chat_author_label(msg_loc, msg.get_author());
    let mounted_msg: NodeId = if !msg.get_citations().is_empty() {
        let citations_sig: Signal<Vec<CitationSource>> = Signal::new(msg.get_citations().clone());
        view! {
            EuvChatMessage {
                role: msg.get_role()
                content: content_sig
                is_streaming: is_streaming_sig
                tokens: tokens
                message_id: msg.get_id().clone()
                author: display_author
                timestamp: msg.get_timestamp().clone()
                attachments: msg.get_attachments().clone()
                tool_calls: msg.get_tool_calls().clone()
                token_usage: usage_str
                code_blocks_collapsed_by_default: true
                full_width_bubble: msg.get_role() != ChatRole::User
                style: msg_item_style
                citations: citations_sig
                on_copy: on_copy_msg
                on_regenerate: on_regen_msg
            }
        }
    } else {
        view! {
            EuvChatMessage {
                role: msg.get_role()
                content: content_sig
                is_streaming: is_streaming_sig
                tokens: tokens
                message_id: msg.get_id().clone()
                author: display_author
                timestamp: msg.get_timestamp().clone()
                attachments: msg.get_attachments().clone()
                tool_calls: msg.get_tool_calls().clone()
                token_usage: usage_str
                code_blocks_collapsed_by_default: true
                full_width_bubble: msg.get_role() != ChatRole::User
                style: msg_item_style
                on_copy: on_copy_msg
                on_regenerate: on_regen_msg
            }
        }
    };
    align_chat_message_bubble_with_author(mounted_msg, msg.get_role());
    let has_message_text: bool =
        !clean_markdown.trim().is_empty() || !msg.get_content().trim().is_empty();
    let hide_empty_user_body: bool =
        msg.get_role() == ChatRole::User && !has_message_text && !msg.get_attachments().is_empty();
    let token_label: String = resolve_message_token_usage_label(msg, clean_markdown.as_str());
    let action_bar_opt: Option<NodeId> = if has_message_text || !token_label.is_empty() {
        let raw_spoken_payload: String = if msg.get_content().trim().is_empty() {
            clean_markdown.clone()
        } else {
            sanitize_chat_message_for_display(msg.get_content().as_str(), false)
        };
        let allow_regenerate: bool = state.is_message_regenerable_in_active_thread(msg);
        Some(mount_chat_message_action_bar(
            mounted_msg,
            msg.get_role(),
            msg.get_id().clone(),
            raw_spoken_payload,
            token_label,
            (is_compact, allow_regenerate),
            (state, tokens),
        ))
    } else {
        None
    };
    let ctx: Context = Context::current();
    let legacy_actions: Option<NodeId> = ctx.get_scene().with_write(
        |tree: &mut SceneTree| -> Option<NodeId> {
            if hide_empty_user_body && let Some(host_id) = tree.children_iter(mounted_msg).nth(1) {
                let mut stack: Vec<NodeId> = vec![host_id];
                while let Some(nid) = stack.pop() {
                    let is_empty_txt: bool = tree.get_node(nid).is_some_and(|n: &SceneNode| {
                        matches!(n.get_kind(), NodeKind::Text(s) if s.trim().is_empty())
                    });
                    if is_empty_txt && let Some(n) = tree.get_node_mut(nid) {
                        let _: &mut LayoutStyle = n
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(Display::None);
                        tree.mark_dirty(nid, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    for child in tree.children_iter(nid) {
                        stack.push(child);
                    }
                }
            }
            tree.children_iter(mounted_msg).nth(2)
        },
        None,
    );
    if let Some(legacy_id) = legacy_actions {
        ctx.get_scene()
            .remove_and_dispose_child(mounted_msg, legacy_id);
    }
    if let Some(action_bar) = action_bar_opt {
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_child(mounted_msg, action_bar);
            },
            (),
        );
    }
    mounted_msg
}

/// Checks without allocating whether `markdown` contains at least one fenced `openui` / `openui-lang` / `openui_lang` block header.
///
/// # Arguments
///
/// - `&str` - Cleaned Markdown buffer.
///
/// # Returns
///
/// - `bool` - `true` when an OpenUI fence header is present.
#[must_use]
fn markdown_contains_openui_fence(markdown: &str) -> bool {
    if !markdown.contains("```") {
        return false;
    }
    for line in markdown.lines() {
        let trimmed: &str = line.trim();
        if let Some(after_fence) = trimmed.strip_prefix("```") {
            let tag: &str = after_fence.trim();
            if tag.eq_ignore_ascii_case(FENCE_TAG_OPENUI)
                || tag.eq_ignore_ascii_case(FENCE_TAG_OPENUI_LANG)
                || tag.eq_ignore_ascii_case(FENCE_TAG_OPENUI_UNDERSCORE)
            {
                return true;
            }
        }
    }
    false
}

/// Finds the byte offset immediately after the closing fence line of the last completed OpenUI block in `markdown`, returning `None` if an OpenUI fence is still open or none completed.
///
/// # Arguments
///
/// - `&str` - Cleaned Markdown buffer.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset right after the final completed OpenUI closing fence line.
#[must_use]
fn last_closed_openui_fence_end(markdown: &str) -> Option<usize> {
    let mut in_ui_fence: bool = false;
    let mut last_close_end: Option<usize> = None;
    let mut offset: usize = 0;
    for chunk in markdown.split_inclusive('\n') {
        let trimmed: &str = chunk.trim();
        if !in_ui_fence {
            if let Some(after_fence) = trimmed.strip_prefix("```") {
                let tag: &str = after_fence.trim();
                if tag.eq_ignore_ascii_case(FENCE_TAG_OPENUI)
                    || tag.eq_ignore_ascii_case(FENCE_TAG_OPENUI_LANG)
                    || tag.eq_ignore_ascii_case(FENCE_TAG_OPENUI_UNDERSCORE)
                {
                    in_ui_fence = true;
                }
            }
        } else if trimmed == "```" {
            in_ui_fence = false;
            last_close_end = Some(offset + chunk.len());
        }
        offset += chunk.len();
    }
    if in_ui_fence { None } else { last_close_end }
}

/// Computes a fast deterministic 64-bit hash over UTF-8 bytes for OpenUI prefix-cache validation.
///
/// # Arguments
///
/// - `&str` - Slice to fingerprint.
///
/// # Returns
///
/// - `u64` - 64-bit hash value.
#[must_use]
fn hash_streaming_prefix(text: &str) -> u64 {
    let mut hasher: DefaultHasher = DefaultHasher::new();
    text.as_bytes().hash(&mut hasher);
    hasher.finish()
}

/// Splits a live streaming assistant Markdown buffer into clean prose (with fenced `openui`/`euv-ui` blocks stripped) and progressively parsed native [`DynamicUiBlock`] entries.
///
/// # Arguments
///
/// - `&str` - Raw streaming Markdown content.
///
/// # Returns
///
/// - `(String, Vec<DynamicUiBlock>)` - Clean prose Markdown and compiled progressive dynamic UI blocks.
#[must_use]
pub(crate) fn split_streaming_markdown_and_openui(raw: &str) -> (String, Vec<DynamicUiBlock>) {
    let clean_raw: String = sanitize_chat_message_for_display(raw, true);
    if !markdown_contains_openui_fence(clean_raw.as_str()) {
        return (clean_raw, Vec::new());
    }
    let parsed: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(clean_raw.as_str());
    if parsed.get_ui_block_count() == 0 && !parsed.get_has_pending_ui_stream() {
        return (clean_raw, Vec::new());
    }
    let mut prose_parts: Vec<String> = Vec::new();
    let mut blocks: Vec<DynamicUiBlock> = Vec::new();
    for seg in parsed.get_segments().iter() {
        match seg {
            ParsedResponseSegment::Markdown(md) => {
                if !md.trim().is_empty() {
                    prose_parts.push(md.clone());
                }
            }
            ParsedResponseSegment::UiBlock(blk) => {
                if !matches!(blk, DynamicUiBlock::ApprovalGate { .. }) {
                    blocks.push(blk.clone());
                }
            }
            ParsedResponseSegment::StreamingUiPlaceholder { .. } => {}
        }
    }
    (prose_parts.join("\n\n"), blocks)
}

/// Splits a live streaming assistant Markdown buffer into clean prose and native [`DynamicUiBlock`] entries while reusing previously compiled completed OpenUI blocks on trailing prose tokens.
///
/// # Arguments
///
/// - `&str` - Raw streaming Markdown content.
/// - `&mut StreamingOpenUiParseCache` - Per-host memoized closed OpenUI prefix cache.
///
/// # Returns
///
/// - `(String, Vec<DynamicUiBlock>)` - Clean prose Markdown and compiled progressive dynamic UI blocks.
#[must_use]
pub(crate) fn split_streaming_markdown_and_openui_cached(
    raw: &str,
    cache: &mut StreamingOpenUiParseCache,
) -> (String, Vec<DynamicUiBlock>) {
    let clean_raw: String = sanitize_chat_message_for_display(raw, true);
    if !markdown_contains_openui_fence(clean_raw.as_str()) {
        if cache.get_has_closed_ui() {
            *cache = StreamingOpenUiParseCache::default();
        }
        return (clean_raw, Vec::new());
    }
    if cache.get_has_closed_ui() {
        let prefix_len: usize = cache.get_closed_prefix_len();
        if clean_raw.len() >= prefix_len
            && clean_raw.is_char_boundary(prefix_len)
            && hash_streaming_prefix(&clean_raw[..prefix_len]) == cache.get_closed_prefix_hash()
            && !clean_raw[prefix_len..].contains("```")
        {
            let tail_trimmed: &str = clean_raw[prefix_len..].trim();
            let prefix_prose: &str = cache.get_closed_prefix_prose().as_str();
            let prose: String = if prefix_prose.is_empty() {
                tail_trimmed.to_string()
            } else if tail_trimmed.is_empty() {
                prefix_prose.to_string()
            } else {
                format!("{prefix_prose}\n\n{tail_trimmed}")
            };
            return (prose, cache.get_closed_blocks().clone());
        }
    }
    let parsed: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(clean_raw.as_str());
    if parsed.get_ui_block_count() == 0 && !parsed.get_has_pending_ui_stream() {
        *cache = StreamingOpenUiParseCache::default();
        return (clean_raw, Vec::new());
    }
    let mut prose_parts: Vec<String> = Vec::new();
    let mut blocks: Vec<DynamicUiBlock> = Vec::new();
    for seg in parsed.get_segments().iter() {
        match seg {
            ParsedResponseSegment::Markdown(md) => {
                if !md.trim().is_empty() {
                    prose_parts.push(md.clone());
                }
            }
            ParsedResponseSegment::UiBlock(blk) => {
                if !matches!(blk, DynamicUiBlock::ApprovalGate { .. }) {
                    blocks.push(blk.clone());
                }
            }
            ParsedResponseSegment::StreamingUiPlaceholder { .. } => {}
        }
    }
    if !parsed.get_has_pending_ui_stream()
        && let Some(close_end) = last_closed_openui_fence_end(clean_raw.as_str())
    {
        let prefix_slice: &str = &clean_raw[..close_end];
        let (prefix_prose, prefix_blocks): (String, Vec<DynamicUiBlock>) =
            if close_end == clean_raw.len() {
                (prose_parts.join("\n\n"), blocks.clone())
            } else {
                split_streaming_markdown_and_openui(prefix_slice)
            };
        let mut next_cache: StreamingOpenUiParseCache = StreamingOpenUiParseCache::default();
        let _: &mut StreamingOpenUiParseCache = next_cache
            .set_closed_prefix_len(close_end)
            .set_closed_prefix_hash(hash_streaming_prefix(prefix_slice))
            .set_has_closed_ui(true)
            .set_closed_prefix_prose(prefix_prose)
            .set_closed_blocks(prefix_blocks);
        *cache = next_cache;
    } else if cache.get_has_closed_ui() {
        *cache = StreamingOpenUiParseCache::default();
    }
    (prose_parts.join("\n\n"), blocks)
}

/// Derives a clean prose signal and a live progressive `DynamicUiBlockView` host container from a raw streaming text segment signal.
///
/// # Arguments
///
/// - `Signal<String>` - Raw streaming Markdown text signal.
/// - `bool` - `true` when the host is mounted directly below an `EuvChatMessage` and needs avatar-column horizontal gutters.
/// - `Option<NodeId>` - Optional top-level fullscreen parking host that preserves active fullscreen portals when streaming OpenUI children rebuild.
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `(Signal<String>, NodeId)` - Prose-only Markdown signal and mounted progressive OpenUI container node.
#[must_use]
fn mount_streaming_openui_host(
    raw_sig: Signal<String>,
    apply_avatar_gutter: bool,
    fs_parking_host: Option<NodeId>,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> (Signal<String>, NodeId) {
    let init_raw: String = raw_sig.get_untracked();
    let (init_prose, init_blocks): (String, Vec<DynamicUiBlock>) =
        split_streaming_markdown_and_openui(&init_raw);
    let init_has_blocks: bool = !init_blocks.is_empty();
    let prose_sig: Signal<String> = Signal::new(init_prose);
    let blocks_sig: Signal<Vec<DynamicUiBlock>> = Signal::new(init_blocks);
    let host_pad: Edges = if apply_avatar_gutter {
        let root_w: f32 = Context::current()
            .get_scene()
            .with_read(current_scene_root_width, 0.0);
        let (left_gutter, right_gutter): (f32, f32) =
            chat_message_horizontal_gutters(root_w, false);
        Edges::new(0.0, right_gutter, 0.0, left_gutter)
    } else {
        Edges::default()
    };
    let host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(host_pad)
        Flex::Shrink(FlexFactor::None)
        if init_has_blocks { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let host_node: NodeId = view! {
        column {
            style: host_style
        }
    };
    let st_dyn: AgentClientState = state.clone();
    let ctx: Context = Context::current();
    let scene_vis: SceneHandle = ctx.get_scene().clone();
    let ctx_bind: Context = ctx.clone();
    let openui_parse_cache: Rc<RefCell<StreamingOpenUiParseCache>> =
        Rc::new(RefCell::new(StreamingOpenUiParseCache::default()));
    let mounted_cache: Rc<RefCell<Vec<(DynamicUiBlock, NodeId)>>> =
        Rc::new(RefCell::new(Vec::new()));
    let mounted_cache_bind: Rc<RefCell<Vec<(DynamicUiBlock, NodeId)>>> = Rc::clone(&mounted_cache);
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let (next_prose, next_blocks): (String, Vec<DynamicUiBlock>) =
                raw_sig.with_ref(|cur: &String| match openui_parse_cache.try_borrow_mut() {
                    Ok(mut cache) => {
                        split_streaming_markdown_and_openui_cached(cur.as_str(), &mut cache)
                    }
                    Err(_) => split_streaming_markdown_and_openui(cur.as_str()),
                });
            let _: bool = prose_sig.set_if_changed(next_prose);
            let _: bool = blocks_sig.set_if_changed(next_blocks);
        });
        Effect::new(move || {
            let cur_blocks: Vec<DynamicUiBlock> = blocks_sig.get();
            let next_disp: Display = if cur_blocks.is_empty() {
                Display::None
            } else {
                Display::Flex
            };
            if cur_blocks.is_empty() {
                if let Some(park_host) = fs_parking_host {
                    park_fullscreen_subtrees_from_host(&scene_vis, host_node, park_host, &[]);
                }
                if let Ok(mut cache) = mounted_cache_bind.try_borrow_mut() {
                    cache.clear();
                }
                scene_vis.replace_children_safe(host_node, Vec::new());
                scene_vis.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(host_node) {
                            let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                            if layout.get_display() != next_disp {
                                let _: &mut LayoutStyle = layout.set_display(next_disp);
                                tree.mark_dirty(host_node, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
                return;
            }
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let prev_entries: Vec<(DynamicUiBlock, NodeId)> = mounted_cache_bind
                .try_borrow_mut()
                .map(|mut cache: RefMut<'_, Vec<(DynamicUiBlock, NodeId)>>| take(&mut *cache))
                .unwrap_or_default();
            let mut next_entries: Vec<(DynamicUiBlock, NodeId)> =
                Vec::with_capacity(cur_blocks.len());
            let mut nodes: Vec<NodeId> = Vec::with_capacity(cur_blocks.len());
            Context::with(ctx_bind.clone(), || {
                for (idx, blk) in cur_blocks.into_iter().enumerate() {
                    let reused: Option<NodeId> = match prev_entries.get(idx) {
                        Some((prev_blk, prev_node)) if *prev_blk == blk => Some(*prev_node),
                        _ => None,
                    };
                    let node_id: NodeId = match reused {
                        Some(existing) => existing,
                        None => view! {
                            DynamicUiBlockView {
                                block: blk.clone()
                                state: st_dyn.clone()
                                tokens: live_tok
                            }
                        },
                    };
                    next_entries.push((blk, node_id));
                    nodes.push(node_id);
                }
            });
            if let Ok(mut cache) = mounted_cache_bind.try_borrow_mut() {
                *cache = next_entries;
            }
            if let Some(park_host) = fs_parking_host {
                park_fullscreen_subtrees_from_host(&scene_vis, host_node, park_host, &nodes);
            }
            scene_vis.replace_children_safe(host_node, nodes);
            scene_vis.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(host_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_display() != next_disp {
                            let _: &mut LayoutStyle = layout.set_display(next_disp);
                            tree.mark_dirty(host_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(host_node, sync_scope);
        },
        (),
    );
    (prose_sig, host_node)
}

/// Body of the `mount_timeline_continuation_bubble_reactive` free function.
///
/// # Arguments
///
/// - `Signal<String>` - A `Signal<String>` parameter.
/// - `Signal<bool>` - A `Signal<bool>` parameter.
/// - `Option<NodeId>` - Optional top-level fullscreen parking host preserving active fullscreen portals.
/// - `&AgentClientState` - Shared reference to a `AgentClientState`.
/// - `ThemeTokens` - A `ThemeTokens` parameter.
///
/// # Returns
///
/// - `NodeId` - A `NodeId` value.
fn mount_timeline_continuation_bubble_reactive(
    content_sig: Signal<String>,
    streaming_sig: Signal<bool>,
    fs_parking_host: Option<NodeId>,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let card_surf: SurfaceColors = pal.surface(SurfaceRole::Card);
    let (prose_sig, openui_host): (Signal<String>, NodeId) =
        mount_streaming_openui_host(content_sig, false, fs_parking_host, state, tokens);
    let st_copy: AgentClientState = state.clone();
    let md_node: NodeId = view! {
        EuvStreamingMarkdown {
            content: prose_sig
            is_streaming: streaming_sig
            tokens: tokens
            code_blocks_collapsed_by_default: true
            on_copy: move |raw: &str| {
                let copy_loc: AppLocale = st_copy.active_locale_untracked();
                handle_chat_copy_snippet(&st_copy, raw, t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_MD));
            }
        }
    };
    let root_w: f32 = Context::current()
        .get_scene()
        .with_read(current_scene_root_width, 0.0);
    let is_ultra_narrow: bool = root_w > 0.0 && root_w < CHAT_MSG_ULTRA_NARROW_VIEWPORT_PX;
    let (left_gutter, right_gutter): (f32, f32) = chat_message_horizontal_gutters(root_w, false);
    let bubble_pad: Edges = if is_ultra_narrow {
        Edges::new(10.0, 10.0, 10.0, 10.0)
    } else {
        Edges::new(11.0, 15.0, 11.0, 15.0)
    };
    let init_has_prose: bool = !prose_sig.get_untracked().trim().is_empty();
    let bubble_style: Style = style! {
        Layout::Display(if init_has_prose { Display::Flex } else { Display::None })
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Percent(100.0))
        Width::Min(Length::Number(44.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Start)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(bubble_pad)
        Flex::Shrink(FlexFactor::None)
        Paint::Background(card_surf.get_bg())
        Paint::Border(Border::new(geo.get_border_width(), card_surf.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_lg()))
        Text::SelectMode(TextSelectMode::SelectAndCopy)
    };
    let outer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Start)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(0.0, right_gutter, 0.0, left_gutter))
        Flex::Shrink(FlexFactor::None)
        Paint::Background(COLOR_TRANSPARENT)
    };
    let mut bubble_node: NodeId = NodeId::default();
    let wrapper: NodeId = view! {
        column {
            style: outer_style
            column {
                node_ref: bubble_node
                style: bubble_style
                { md_node }
            }
            { openui_host }
        }
    };
    let prose_scene: SceneHandle = Context::current().get_scene().clone();
    let cont_scratch: Rc<RefCell<(Vec<NodeId>, Vec<NodeId>)>> =
        Rc::new(RefCell::new((Vec::with_capacity(32), Vec::new())));
    let (prose_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let has_prose: bool = prose_sig
                .try_with_ref(|txt: &String| !txt.trim().is_empty())
                .unwrap_or(false);
            let want_disp: Display = if has_prose {
                Display::Flex
            } else {
                Display::None
            };
            prose_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(bubble_node)
                        && node.style_ref().get_layout().get_display() != want_disp
                    {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_display(want_disp);
                        tree.mark_dirty(bubble_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Ok(mut guard) = cont_scratch.try_borrow_mut() {
                        let (stack, code_children): &mut (Vec<NodeId>, Vec<NodeId>) = &mut guard;
                        enable_selectable_text_in_bubble_subtree_with_scratch(
                            tree,
                            bubble_node,
                            stack,
                            code_children,
                        );
                    } else {
                        enable_selectable_text_in_bubble_subtree(tree, bubble_node);
                    }
                },
                (),
            );
        })
    });
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            enable_selectable_text_in_bubble_subtree(tree, bubble_node);
            tree.attach_scope(wrapper, prose_scope);
        },
        (),
    );
    wrapper
}

/// Mounts a continuation assistant Markdown bubble inside a multi-segment chronological turn without repeating the avatar and author header chrome.
///
/// # Arguments
///
/// - `&str` - Markdown prose content for this continuation segment.
/// - `bool` - `true` when this continuation segment is currently streaming live.
/// - `&AgentClientState` - Shared reactive client state for code-block copy logging.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted continuation bubble wrapper handle.
#[must_use]
fn mount_timeline_continuation_bubble(
    markdown: &str,
    is_streaming: bool,
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let clean_md: String = SwarmBoardEngine::strip_sentinel_markers(markdown);
    let content_sig: Signal<String> = Signal::new(clean_md);
    let streaming_sig: Signal<bool> = Signal::new(is_streaming);
    mount_timeline_continuation_bubble_reactive(content_sig, streaming_sig, None, state, tokens)
}

/// Normalizes an arbitrary peer, MCP server, or plugin name into a stable lowercase topology node slug.
///
/// # Arguments
///
/// - `&str` - Raw display or source name.
///
/// # Returns
///
/// - `String` - Sanitized lowercase slug safe for node identifiers.
#[must_use]
fn sanitize_topology_slug(raw: &str) -> String {
    let mut slug: String = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    while slug.ends_with('-') {
        let _: Option<char> = slug.pop();
    }
    if slug.is_empty() {
        CHAT_TOPOLOGY_SRC_WORKSPACE.to_string()
    } else {
        slug
    }
}

/// Truncates a label or output preview cleanly to at most `max_chars` characters on a single line.
///
/// # Arguments
///
/// - `&str` - Source text slice.
/// - `usize` - Maximum character budget.
///
/// # Returns
///
/// - `String` - Single-line truncated display string.
#[must_use]
fn truncate_topology_text(raw: &str, max_chars: usize) -> String {
    let compact: String = raw
        .replace('\n', CHAT_VOICE_NOTICE_LINE_SEP)
        .trim()
        .to_string();
    let count: usize = grapheme_count(&compact);
    if count <= max_chars || max_chars <= 3 {
        return compact;
    }
    let prefix: &str = take_graphemes(&compact, max_chars - 3);
    format!("{prefix}...")
}

/// Returns the visual severity priority rank of a [`TopologyNodeStatus`].
///
/// # Arguments
///
/// - `TopologyNodeStatus` - Status variant to rank.
///
/// # Returns
///
/// - `u8` - Monotonic severity rank (`0` = Idle .. `4` = Running).
#[must_use]
fn topology_status_rank(status: TopologyNodeStatus) -> u8 {
    match status {
        TopologyNodeStatus::Idle => 0,
        TopologyNodeStatus::Succeeded => 1,
        TopologyNodeStatus::Failed => 2,
        TopologyNodeStatus::AwaitingApproval => 3,
        TopologyNodeStatus::Running => 4,
    }
}

/// Merges two [`TopologyNodeStatus`] values according to visual severity precedence (`Running > AwaitingApproval > Failed > Succeeded > Idle`).
///
/// # Arguments
///
/// - `TopologyNodeStatus` - Current accumulated node status.
/// - `TopologyNodeStatus` - Incoming call or worker status.
///
/// # Returns
///
/// - `TopologyNodeStatus` - Higher-priority status.
#[must_use]
fn merge_topology_status(
    current: TopologyNodeStatus,
    incoming: TopologyNodeStatus,
) -> TopologyNodeStatus {
    if topology_status_rank(incoming) >= topology_status_rank(current) {
        incoming
    } else {
        current
    }
}

/// Maps an [`AgentCallStatus`] to its corresponding [`TopologyNodeStatus`].
///
/// # Arguments
///
/// - `AgentCallStatus` - Individual call record lifecycle state.
///
/// # Returns
///
/// - `TopologyNodeStatus` - Equivalent graph node status.
#[must_use]
fn call_status_to_topology_status(status: AgentCallStatus) -> TopologyNodeStatus {
    match status {
        AgentCallStatus::Running => TopologyNodeStatus::Running,
        AgentCallStatus::AwaitingApproval => TopologyNodeStatus::AwaitingApproval,
        AgentCallStatus::Failed | AgentCallStatus::Cancelled => TopologyNodeStatus::Failed,
        AgentCallStatus::Succeeded => TopologyNodeStatus::Succeeded,
    }
}

/// Classifies an [`AgentCallRecord`] into its destination topology node `(node_id, label, role_badge, layer)`.
///
/// # Arguments
///
/// - `&AgentCallRecord` - Call record to classify.
/// - `&[A2aPeerProfile]` - Registered remote A2A peers for matching delegated calls.
/// - `AppLocale` - Active UI locale for default node labels and role badges.
///
/// # Returns
///
/// - `(String, String, String, TopologyNodeLayer)` - Destination node identifier, label, role badge, and layer.
#[must_use]
fn classify_call_topology_target(
    record: &AgentCallRecord,
    a2a_peers: &[A2aPeerProfile],
    locale: AppLocale,
) -> (String, String, String, TopologyNodeLayer) {
    let lower_name: String = record.get_name().to_ascii_lowercase();
    let src_trimmed: &str = record.get_source_label().trim();
    let lower_src: String = src_trimmed.to_ascii_lowercase();
    let lower_args: String = record.get_arguments_json().to_ascii_lowercase();
    if lower_name.starts_with(CHAT_TOPOLOGY_TOOL_PREFIX_A2A) || lower_src == CHAT_TOPOLOGY_SRC_A2A {
        for peer in a2a_peers.iter() {
            let pid_lower: String = peer.get_id().to_ascii_lowercase();
            let pname_lower: String = peer.get_name().to_ascii_lowercase();
            let purl_lower: String = peer.get_url().to_ascii_lowercase();
            let matched: bool = (!pid_lower.is_empty() && lower_args.contains(&pid_lower))
                || (!pname_lower.is_empty() && lower_args.contains(&pname_lower))
                || (!purl_lower.is_empty() && lower_args.contains(&purl_lower));
            if matched {
                let lbl: String = if peer.get_name().trim().is_empty() {
                    peer.get_id().clone()
                } else {
                    peer.get_name().clone()
                };
                return (
                    format!("{CHAT_TOPOLOGY_PREFIX_A2A}{}", peer.get_id()),
                    lbl,
                    CHAT_TOPOLOGY_ROLE_A2A.to_string(),
                    TopologyNodeLayer::AgentPeer,
                );
            }
        }
        return (
            CHAT_TOPOLOGY_NODE_A2A_REMOTE.to_string(),
            t(locale, I18N_KEY_CHAT_TOPOLOGY_A2A_PEER).to_string(),
            CHAT_TOPOLOGY_ROLE_A2A.to_string(),
            TopologyNodeLayer::AgentPeer,
        );
    }
    if lower_name.starts_with(CHAT_TOPOLOGY_TOOL_PREFIX_SWARM)
        || lower_name.contains(CHAT_TOPOLOGY_TOOL_PREFIX_SUBAGENT)
        || lower_src == CHAT_TOPOLOGY_SRC_SWARM
    {
        return (
            CHAT_TOPOLOGY_NODE_SWARM_BOARD.to_string(),
            t(locale, I18N_KEY_CHAT_TOPOLOGY_SWARM_BOARD).to_string(),
            t(locale, I18N_KEY_NAV_SWARM).to_string(),
            TopologyNodeLayer::AgentPeer,
        );
    }
    let tool_role: &str = t(locale, I18N_KEY_COMMON_TOOL);
    match record.get_category() {
        AgentCallCategory::McpCall => {
            let slug_src: &str = if src_trimmed.is_empty() {
                CHAT_TOPOLOGY_LABEL_MCP_DEFAULT
            } else {
                src_trimmed
            };
            let label: String = if src_trimmed.is_empty() {
                t(locale, I18N_KEY_CHAT_TOPOLOGY_MCP_SERVER).to_string()
            } else {
                src_trimmed.to_string()
            };
            let slug: String = sanitize_topology_slug(slug_src);
            (
                format!("{CHAT_TOPOLOGY_PREFIX_MCP}{slug}"),
                label,
                t(locale, I18N_KEY_INSPECTOR_FILTER_MCP).to_string(),
                TopologyNodeLayer::ToolDomain,
            )
        }
        AgentCallCategory::SkillLoad => (
            CHAT_TOPOLOGY_DOMAIN_SKILLS.to_string(),
            t(locale, I18N_KEY_INSPECTOR_FILTER_SKILLS).to_string(),
            t(locale, I18N_KEY_COMMON_SKILL).to_string(),
            TopologyNodeLayer::ToolDomain,
        ),
        AgentCallCategory::ClientControl => {
            if CHAT_TOPOLOGY_KW_VISION
                .iter()
                .any(|kw: &&str| lower_name.contains(*kw))
            {
                (
                    CHAT_TOPOLOGY_DOMAIN_VISION.to_string(),
                    t(locale, I18N_KEY_COMMON_VISION).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else if CHAT_TOPOLOGY_KW_VOICE
                .iter()
                .any(|kw: &&str| lower_name.contains(*kw))
            {
                (
                    CHAT_TOPOLOGY_DOMAIN_VOICE.to_string(),
                    t(locale, I18N_KEY_NAV_VOICE).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else if CHAT_TOPOLOGY_KW_UI
                .iter()
                .any(|kw: &&str| lower_name.contains(*kw))
            {
                (
                    CHAT_TOPOLOGY_DOMAIN_UI.to_string(),
                    t(locale, I18N_KEY_CHAT_TOPOLOGY_UI).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else {
                (
                    CHAT_TOPOLOGY_DOMAIN_CLIENT.to_string(),
                    t(locale, I18N_KEY_COMMON_CLIENT).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            }
        }
        AgentCallCategory::ToolCall => {
            if CHAT_TOPOLOGY_KW_FS
                .iter()
                .any(|kw: &&str| lower_name.contains(*kw))
            {
                (
                    CHAT_TOPOLOGY_DOMAIN_FS.to_string(),
                    t(locale, I18N_KEY_COMMON_FILESYSTEM).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else if CHAT_TOPOLOGY_KW_SHELL
                .iter()
                .any(|kw: &&str| lower_name.contains(*kw))
            {
                (
                    CHAT_TOPOLOGY_DOMAIN_SHELL.to_string(),
                    t(locale, I18N_KEY_COMMON_SHELL).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else if CHAT_TOPOLOGY_KW_VISION
                .iter()
                .any(|kw: &&str| lower_name.contains(*kw))
            {
                (
                    CHAT_TOPOLOGY_DOMAIN_VISION.to_string(),
                    t(locale, I18N_KEY_COMMON_VISION).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else if CHAT_TOPOLOGY_KW_WEB
                .iter()
                .any(|kw: &&str| lower_name.contains(*kw))
            {
                (
                    CHAT_TOPOLOGY_DOMAIN_WEB.to_string(),
                    t(locale, I18N_KEY_COMMON_WEB).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else if CHAT_TOPOLOGY_KW_UI
                .iter()
                .any(|kw: &&str| lower_name.contains(*kw))
            {
                (
                    CHAT_TOPOLOGY_DOMAIN_UI.to_string(),
                    t(locale, I18N_KEY_CHAT_TOPOLOGY_UI).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else if CHAT_TOPOLOGY_KW_VOICE
                .iter()
                .any(|kw: &&str| lower_name.contains(*kw))
            {
                (
                    CHAT_TOPOLOGY_DOMAIN_VOICE.to_string(),
                    t(locale, I18N_KEY_NAV_VOICE).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else if !src_trimmed.is_empty()
                && lower_src != CHAT_TOPOLOGY_SRC_BUILTIN
                && lower_src != CHAT_TOPOLOGY_SRC_WORKSPACE
            {
                let slug: String = sanitize_topology_slug(src_trimmed);
                (
                    format!("{CHAT_TOPOLOGY_PREFIX_PLUGIN}{slug}"),
                    src_trimmed.to_string(),
                    t(locale, I18N_KEY_COMMON_PLUGIN).to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            } else {
                (
                    CHAT_TOPOLOGY_DOMAIN_TOOLS.to_string(),
                    t(locale, I18N_KEY_SKILLS_SCOPE_WORKSPACE).to_string(),
                    tool_role.to_string(),
                    TopologyNodeLayer::ToolDomain,
                )
            }
        }
    }
}

/// Inserts or updates a directed edge inside the topology edge map.
///
/// # Arguments
///
/// - `&mut BTreeMap<(String, String), AgentTopologyEdge>` - Mutable edge accumulator keyed by `(from_id, to_id)`.
/// - `&str` - Source node identifier.
/// - `&str` - Destination node identifier.
/// - `bool` - Whether this invocation is actively running.
/// - `bool` - Whether this invocation failed or was cancelled.
/// - `u64` - Duration in milliseconds contributed by this invocation.
/// - `&str` - Latest tool or message label traversing this edge.
fn upsert_topology_edge(
    edges: &mut BTreeMap<(String, String), AgentTopologyEdge>,
    from_id: &str,
    to_id: &str,
    active_running: bool,
    failed: bool,
    duration_ms: u64,
    latest_label: &str,
) {
    if from_id == to_id {
        return;
    }
    let key: (String, String) = (from_id.to_string(), to_id.to_string());
    if let Some(existing) = edges.get_mut(&key) {
        let next_count: usize = existing.get_call_count().saturating_add(1);
        let next_active: bool = existing.get_active_running() || active_running;
        let next_failed: usize = existing
            .get_failed_count()
            .saturating_add(usize::from(failed));
        let next_dur: u64 = existing.get_total_duration_ms().saturating_add(duration_ms);
        let _: &mut AgentTopologyEdge = existing
            .set_call_count(next_count)
            .set_active_running(next_active)
            .set_failed_count(next_failed)
            .set_total_duration_ms(next_dur);
        if !latest_label.is_empty() {
            let _: &mut AgentTopologyEdge = existing.set_latest_label(latest_label.to_string());
        }
    } else {
        let edge: AgentTopologyEdge = AgentTopologyEdge::new(
            from_id.to_string(),
            to_id.to_string(),
            1,
            active_running,
            usize::from(failed),
            duration_ms,
            latest_label.to_string(),
        );
        let _: Option<AgentTopologyEdge> = edges.insert(key, edge);
    }
}

/// Builds a deterministic layered directed Agent Call Topology Graph from persisted calls, live streaming calls, Swarm board activity, and registered A2A peers.
///
/// # Arguments
///
/// - `&str` - Active model or coordinator display label.
/// - `&[AgentCallRecord]` - Persisted call records for the active thread.
/// - `&[AgentCallRecord]` - Live streaming call records for the currently running turn.
/// - `&SwarmBoardSnapshot` - Live inline Swarm worker roster and board messages.
/// - `&[A2aPeerProfile]` - Registered remote A2A peer profiles.
///
/// # Returns
///
/// - `AgentCallTopologyGraph` - Layered graph with non-overlapping normalized `(x, y)` coordinates and directed call edges.
#[cfg(test)]
#[must_use]
pub(crate) fn build_session_call_topology(
    active_model: &str,
    persisted_calls: &[AgentCallRecord],
    streaming_calls: &[AgentCallRecord],
    swarm_snapshot: &SwarmBoardSnapshot,
    a2a_peers: &[A2aPeerProfile],
) -> AgentCallTopologyGraph {
    let (node_map, edge_map, live_active): TopologyParts = build_session_call_topology_parts(
        active_model,
        persisted_calls,
        streaming_calls,
        swarm_snapshot,
        a2a_peers,
        AppLocale::En,
    );
    position_topology_graph(node_map, edge_map, live_active)
}

/// Builds the unpositioned topology node and edge maps shared by the public graph builder and the live state builder.
///
/// # Arguments
///
/// - `&str` - Active model or coordinator display label.
/// - `&[AgentCallRecord]` - Persisted call records for the active thread.
/// - `&[AgentCallRecord]` - Live streaming call records for the currently running turn.
/// - `&SwarmBoardSnapshot` - Live inline Swarm worker roster and board messages.
/// - `&[A2aPeerProfile]` - Registered remote A2A peer profiles.
/// - `AppLocale` - Active UI locale for default node labels and role badges.
///
/// # Returns
///
/// - `TopologyParts` - Unpositioned nodes, edges, and live-active flag.
fn build_session_call_topology_parts(
    active_model: &str,
    persisted_calls: &[AgentCallRecord],
    streaming_calls: &[AgentCallRecord],
    swarm_snapshot: &SwarmBoardSnapshot,
    a2a_peers: &[A2aPeerProfile],
    locale: AppLocale,
) -> TopologyParts {
    let mut node_map: BTreeMap<String, AgentTopologyNode> = BTreeMap::new();
    let mut edge_map: BTreeMap<(String, String), AgentTopologyEdge> = BTreeMap::new();
    let coord_role: &str = t(locale, I18N_KEY_CHAT_TOPOLOGY_LEGEND_COORDINATOR);
    let coord_label: String = if active_model.trim().is_empty() {
        coord_role.to_string()
    } else {
        active_model.trim().to_string()
    };
    let mut coord_node: AgentTopologyNode = AgentTopologyNode::new(
        CHAT_TOPOLOGY_NODE_COORDINATOR.to_string(),
        coord_label,
        coord_role.to_string(),
        TopologyNodeLayer::Coordinator,
        TopologyNodeStatus::Idle,
    );
    let _: &mut AgentTopologyNode = coord_node.set_norm_x(0.5).set_norm_y(0.16);
    let _: Option<AgentTopologyNode> =
        node_map.insert(CHAT_TOPOLOGY_NODE_COORDINATOR.to_string(), coord_node);
    let mut live_active: bool = false;
    let mut worker_ids_by_name: BTreeMap<String, String> = BTreeMap::new();
    for worker in swarm_snapshot.get_workers().iter() {
        let w_name: String = worker.get_name().trim().to_string();
        if w_name.is_empty() {
            continue;
        }
        let nid: String = format!("{CHAT_TOPOLOGY_PREFIX_SWARM}{w_name}");
        let st: TopologyNodeStatus = match worker.get_state() {
            SwarmWorkerState::Working => {
                live_active = true;
                TopologyNodeStatus::Running
            }
            SwarmWorkerState::Done => TopologyNodeStatus::Succeeded,
            SwarmWorkerState::Killed => TopologyNodeStatus::Failed,
            SwarmWorkerState::Waiting => TopologyNodeStatus::Idle,
        };
        let role_badge: String = if worker.get_role().trim().is_empty() {
            t(locale, I18N_KEY_NAV_SWARM).to_string()
        } else {
            worker.get_role().trim().to_string()
        };
        let failed_inc: usize = usize::from(st == TopologyNodeStatus::Failed);
        let mut node: AgentTopologyNode = AgentTopologyNode::new(
            nid.clone(),
            w_name.clone(),
            role_badge,
            TopologyNodeLayer::AgentPeer,
            st,
        );
        let _: &mut AgentTopologyNode = node
            .set_call_count(1)
            .set_failed_count(failed_inc)
            .set_latest_target(truncate_topology_text(worker.get_brief(), 48))
            .set_latest_preview(truncate_topology_text(
                worker.get_brief(),
                CHAT_TOPOLOGY_PREVIEW_MAX_CHARS,
            ))
            .set_norm_x(0.5)
            .set_norm_y(0.5);
        let _: Option<AgentTopologyNode> = node_map.insert(nid.clone(), node);
        let _: Option<String> = worker_ids_by_name.insert(w_name.to_ascii_lowercase(), nid.clone());
        upsert_topology_edge(
            &mut edge_map,
            CHAT_TOPOLOGY_NODE_COORDINATOR,
            &nid,
            st == TopologyNodeStatus::Running,
            st == TopologyNodeStatus::Failed,
            0,
            worker.get_role(),
        );
        if let Some(coord) = node_map.get_mut(CHAT_TOPOLOGY_NODE_COORDINATOR) {
            let merged: TopologyNodeStatus = merge_topology_status(coord.get_status(), st);
            let _: &mut AgentTopologyNode = coord.set_status(merged);
        }
    }
    for post in swarm_snapshot.get_messages().iter() {
        let sender_lower: String = post.get_sender().trim().to_ascii_lowercase();
        let from_id: String =
            if sender_lower == CHAT_TOPOLOGY_NODE_COORDINATOR || sender_lower.is_empty() {
                CHAT_TOPOLOGY_NODE_COORDINATOR.to_string()
            } else if let Some(wid) = worker_ids_by_name.get(&sender_lower) {
                wid.clone()
            } else {
                continue;
            };
        let lower_txt: String = post.get_text().to_ascii_lowercase();
        let snippet: String = truncate_topology_text(post.get_text(), 48);
        let broadcast: bool = lower_txt.contains(CHAT_TOPOLOGY_MENTION_ALL);
        if lower_txt.contains(CHAT_TOPOLOGY_MENTION_COORDINATOR)
            && from_id != CHAT_TOPOLOGY_NODE_COORDINATOR
        {
            upsert_topology_edge(
                &mut edge_map,
                &from_id,
                CHAT_TOPOLOGY_NODE_COORDINATOR,
                false,
                false,
                0,
                &snippet,
            );
        }
        for (w_lower, wid) in worker_ids_by_name.iter() {
            let mention: String = format!("@{w_lower}");
            if (broadcast || lower_txt.contains(&mention)) && from_id != *wid {
                let is_working: bool = node_map.get(wid).is_some_and(|n: &AgentTopologyNode| {
                    n.get_status() == TopologyNodeStatus::Running
                });
                upsert_topology_edge(&mut edge_map, &from_id, wid, is_working, false, 0, &snippet);
                if let Some(target_node) = node_map.get_mut(wid) {
                    let next_c: usize = target_node.get_call_count().saturating_add(1);
                    let _: &mut AgentTopologyNode = target_node
                        .set_call_count(next_c)
                        .set_latest_preview(truncate_topology_text(
                            post.get_text(),
                            CHAT_TOPOLOGY_PREVIEW_MAX_CHARS,
                        ));
                }
            }
        }
    }
    for peer in a2a_peers.iter() {
        if !peer.get_enabled() {
            continue;
        }
        let nid: String = format!("{CHAT_TOPOLOGY_PREFIX_A2A}{}", peer.get_id());
        let label: String = if peer.get_name().trim().is_empty() {
            peer.get_id().clone()
        } else {
            peer.get_name().clone()
        };
        let mut node: AgentTopologyNode = AgentTopologyNode::new(
            nid.clone(),
            label,
            CHAT_TOPOLOGY_ROLE_A2A.to_string(),
            TopologyNodeLayer::AgentPeer,
            TopologyNodeStatus::Idle,
        );
        let _: &mut AgentTopologyNode = node
            .set_latest_target(peer.get_url().clone())
            .set_latest_preview(peer.get_url().clone())
            .set_norm_x(0.5)
            .set_norm_y(0.5);
        let _: Option<AgentTopologyNode> = node_map.insert(nid.clone(), node);
        upsert_topology_edge(
            &mut edge_map,
            CHAT_TOPOLOGY_NODE_COORDINATOR,
            &nid,
            false,
            false,
            0,
            CHAT_TOPOLOGY_ROLE_A2A,
        );
    }
    let mut merged_calls: Vec<&AgentCallRecord> =
        Vec::with_capacity(persisted_calls.len() + streaming_calls.len());
    let mut call_index_by_id: BTreeMap<&str, usize> = BTreeMap::new();
    for rec in persisted_calls.iter().chain(streaming_calls.iter()) {
        if let Some(existing_idx) = call_index_by_id.get(rec.get_id().as_str()).copied() {
            merged_calls[existing_idx] = rec;
        } else {
            let idx: usize = merged_calls.len();
            merged_calls.push(rec);
            let _: Option<usize> = call_index_by_id.insert(rec.get_id().as_str(), idx);
        }
    }
    let mut step_seq: usize = 0;
    for rec in merged_calls.into_iter() {
        step_seq = step_seq.saturating_add(1);
        let st: TopologyNodeStatus = call_status_to_topology_status(rec.get_status());
        let is_running: bool = matches!(
            rec.get_status(),
            AgentCallStatus::Running | AgentCallStatus::AwaitingApproval
        );
        let is_failed: bool = matches!(
            rec.get_status(),
            AgentCallStatus::Failed | AgentCallStatus::Cancelled
        );
        if is_running {
            live_active = true;
        }
        let (target_id, target_label, role_badge, layer): (
            String,
            String,
            String,
            TopologyNodeLayer,
        ) = classify_call_topology_target(rec, a2a_peers, locale);
        let preview: String = if rec.get_output_text().trim().is_empty() {
            truncate_topology_text(rec.get_arguments_json(), CHAT_TOPOLOGY_PREVIEW_MAX_CHARS)
        } else {
            truncate_topology_text(rec.get_output_text(), CHAT_TOPOLOGY_PREVIEW_MAX_CHARS)
        };
        if let Some(existing) = node_map.get_mut(&target_id) {
            let next_calls: usize = existing.get_call_count().saturating_add(1);
            let next_failed: usize = existing
                .get_failed_count()
                .saturating_add(usize::from(is_failed));
            let next_dur: u64 = existing
                .get_total_duration_ms()
                .saturating_add(rec.get_duration_ms());
            let next_st: TopologyNodeStatus = merge_topology_status(existing.get_status(), st);
            if existing.get_first_seq() == 0 {
                let _: &mut AgentTopologyNode = existing.set_first_seq(step_seq);
            }
            let _: &mut AgentTopologyNode = existing
                .set_status(next_st)
                .set_call_count(next_calls)
                .set_failed_count(next_failed)
                .set_total_duration_ms(next_dur)
                .set_latest_target(rec.get_name().clone())
                .set_latest_preview(preview.clone());
        } else {
            let mut node: AgentTopologyNode =
                AgentTopologyNode::new(target_id.clone(), target_label, role_badge, layer, st);
            let _: &mut AgentTopologyNode = node
                .set_call_count(1)
                .set_failed_count(usize::from(is_failed))
                .set_total_duration_ms(rec.get_duration_ms())
                .set_latest_target(rec.get_name().clone())
                .set_latest_preview(preview.clone())
                .set_norm_x(0.5)
                .set_norm_y(0.84)
                .set_first_seq(step_seq);
            let _: Option<AgentTopologyNode> = node_map.insert(target_id.clone(), node);
        }
        let src_trimmed: String = rec
            .get_source_label()
            .trim()
            .trim_start_matches('@')
            .to_ascii_lowercase();
        let src_clean: &str = src_trimmed
            .strip_prefix("subagent:")
            .or_else(|| src_trimmed.strip_prefix("worker:"))
            .or_else(|| src_trimmed.strip_prefix("swarm:"))
            .unwrap_or(src_trimmed.as_str())
            .trim();
        let caller_id: String = if let Some(wid) = worker_ids_by_name.get(src_clean) {
            wid.clone()
        } else {
            CHAT_TOPOLOGY_NODE_COORDINATOR.to_string()
        };
        let ordered_label: String = format!("#{step_seq} · {}", rec.get_name());
        upsert_topology_edge(
            &mut edge_map,
            &caller_id,
            &target_id,
            is_running,
            is_failed,
            rec.get_duration_ms(),
            &ordered_label,
        );
        if let Some(edge) = edge_map.get_mut(&(caller_id.clone(), target_id.clone()))
            && edge.get_first_seq() == 0
        {
            let _: &mut AgentTopologyEdge = edge.set_first_seq(step_seq);
        }
        if let Some(coord) = node_map.get_mut(CHAT_TOPOLOGY_NODE_COORDINATOR) {
            let next_calls: usize = coord.get_call_count().saturating_add(1);
            let next_failed: usize = coord
                .get_failed_count()
                .saturating_add(usize::from(is_failed));
            let next_dur: u64 = coord
                .get_total_duration_ms()
                .saturating_add(rec.get_duration_ms());
            let next_st: TopologyNodeStatus = merge_topology_status(coord.get_status(), st);
            let _: &mut AgentTopologyNode = coord
                .set_status(next_st)
                .set_call_count(next_calls)
                .set_failed_count(next_failed)
                .set_total_duration_ms(next_dur)
                .set_latest_target(rec.get_name().clone())
                .set_latest_preview(preview);
        }
    }
    (node_map, edge_map, live_active)
}

/// Positions topology nodes into deterministic non-overlapping layers and materializes the final graph.
///
/// # Arguments
///
/// - `BTreeMap<String, AgentTopologyNode>` - Unpositioned topology nodes keyed by stable identifier.
/// - `BTreeMap<(String, String), AgentTopologyEdge>` - Directed topology edges keyed by endpoint pair.
/// - `bool` - Whether any node or edge is currently active.
///
/// # Returns
///
/// - `AgentCallTopologyGraph` - Layered graph with normalized coordinates and ordered edges.
fn position_topology_graph(
    node_map: BTreeMap<String, AgentTopologyNode>,
    edge_map: BTreeMap<(String, String), AgentTopologyEdge>,
    live_active: bool,
) -> AgentCallTopologyGraph {
    let mut layer0: Vec<AgentTopologyNode> = Vec::new();
    let mut layer1: Vec<AgentTopologyNode> = Vec::new();
    let mut layer2: Vec<AgentTopologyNode> = Vec::new();
    for (_, node) in node_map.into_iter() {
        match node.get_layer() {
            TopologyNodeLayer::Coordinator => layer0.push(node),
            TopologyNodeLayer::AgentPeer => layer1.push(node),
            TopologyNodeLayer::ToolDomain => layer2.push(node),
        }
    }
    let mut active_layers: Vec<Vec<AgentTopologyNode>> = Vec::with_capacity(3);
    if !layer0.is_empty() {
        active_layers.push(layer0);
    }
    if !layer1.is_empty() {
        active_layers.push(layer1);
    }
    if !layer2.is_empty() {
        active_layers.push(layer2);
    }
    let layer_count: usize = active_layers.len();
    let mut positioned_nodes: Vec<AgentTopologyNode> = Vec::new();
    for (layer_idx, mut band) in active_layers.into_iter().enumerate() {
        band.sort_by(|a: &AgentTopologyNode, b: &AgentTopologyNode| {
            let a_ord: usize = if a.get_first_seq() == 0 {
                usize::MAX
            } else {
                a.get_first_seq()
            };
            let b_ord: usize = if b.get_first_seq() == 0 {
                usize::MAX
            } else {
                b.get_first_seq()
            };
            a_ord.cmp(&b_ord).then_with(|| a.get_id().cmp(b.get_id()))
        });
        let norm_y: f32 = match layer_count {
            1 => 0.50,
            2 => {
                if layer_idx == 0 {
                    0.24
                } else {
                    0.76
                }
            }
            _ => match layer_idx {
                0 => 0.17,
                1 => 0.50,
                _ => 0.83,
            },
        };
        let band_len: usize = band.len().max(1);
        for (item_idx, node) in band.iter_mut().enumerate() {
            let norm_x: f32 = ((item_idx as f32) + 0.5) / (band_len as f32);
            let _: &mut AgentTopologyNode = node.set_norm_x(norm_x).set_norm_y(norm_y);
        }
        positioned_nodes.extend(band);
    }
    let mut edges: Vec<AgentTopologyEdge> = edge_map.into_values().collect();
    edges.sort_by(|a: &AgentTopologyEdge, b: &AgentTopologyEdge| {
        let a_ord: usize = if a.get_first_seq() == 0 {
            usize::MAX
        } else {
            a.get_first_seq()
        };
        let b_ord: usize = if b.get_first_seq() == 0 {
            usize::MAX
        } else {
            b.get_first_seq()
        };
        a_ord
            .cmp(&b_ord)
            .then_with(|| a.get_from_id().cmp(b.get_from_id()))
            .then_with(|| a.get_to_id().cmp(b.get_to_id()))
    });
    AgentCallTopologyGraph::new(positioned_nodes, edges, live_active)
}

/// Builds the complete live multi-agent session Call Topology Graph from [`AgentClientState`], covering Coordinator -> Subagents, Swarm Workers, Remote A2A & Remote PC targets, Scheduled Jobs, MCP servers, Plugins, active Skills, and Tool Domains.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `AgentCallTopologyGraph` - Complete layered directed session topology graph.
#[must_use]
pub(crate) fn build_session_call_topology_for_state(
    state: &AgentClientState,
) -> AgentCallTopologyGraph {
    let records_sig: Signal<Vec<AgentCallRecord>> = state.get_thread_call_records();
    let live_calls_sig: Signal<Vec<AgentCallRecord>> = state.get_streaming_call_records();
    let swarm_sig: Signal<SwarmBoardSnapshot> = state.get_swarm_board_snapshot();
    let a2a_sig: Signal<Vec<A2aPeerProfile>> = state.get_a2a_peers();
    let active_thread_id: String = state.get_active_thread_id().get();
    let _active_thread_model_id: String = state.get_active_thread_model_profile_id().get();
    let active_model: String = state
        .resolve_thread_model_profile(&active_thread_id)
        .map(|p: ModelProviderProfile| p.get_model_id().clone())
        .unwrap_or_else(|| {
            state
                .get_model_store()
                .with_ref(|store: &ModelConfigStore| {
                    store
                        .active_profile()
                        .map(|p: &ModelProviderProfile| p.get_model_id().clone())
                        .unwrap_or_default()
                })
        });
    let active_target: ThreadExecutionTarget = state.get_active_thread_target().get();
    let loc: AppLocale = state.get_active_locale().get();
    state.get_progressive_state().track();
    state.get_subagent_tasks_rev().track();
    records_sig.with_ref(|records: &Vec<AgentCallRecord>| {
        live_calls_sig.with_ref(|live_calls: &Vec<AgentCallRecord>| {
            swarm_sig.with_ref(|swarm_snap: &SwarmBoardSnapshot| {
                a2a_sig.with_ref(|a2a_peers: &Vec<A2aPeerProfile>| {
                    let (mut node_map, mut edge_map, mut live_active): TopologyParts =
                        build_session_call_topology_parts(
                            &active_model,
                            records,
                            live_calls,
                            swarm_snap,
                            a2a_peers,
                            loc,
                        );
                    for sub in state.list_subagent_tasks().into_iter().filter(
                        |task: &AsyncSubAgentTaskRecord| {
                            let tid: &str = task.get_thread_id().as_str();
                            let child_tid_opt: Option<&str> = task.try_get_child_thread_id();
                            let parent_tid_opt: Option<&str> = task.try_get_parent_thread_id();
                            tid.is_empty()
                                || tid == active_thread_id.as_str()
                                || child_tid_opt == Some(active_thread_id.as_str())
                                || parent_tid_opt == Some(active_thread_id.as_str())
                        },
                    ) {
                        let raw_name: String = if sub.get_agent_name().trim().is_empty() {
                            sub.get_task_id().clone()
                        } else {
                            sub.get_agent_name().trim().to_string()
                        };
                        let nid: String = format!(
                            "{CHAT_TOPOLOGY_PREFIX_SUBAGENT}{}",
                            sanitize_topology_slug(&raw_name)
                        );
                        let st: TopologyNodeStatus = match sub.get_state() {
                            AsyncSubAgentTaskState::Running | AsyncSubAgentTaskState::Queued => {
                                live_active = true;
                                TopologyNodeStatus::Running
                            }
                            AsyncSubAgentTaskState::Waiting => TopologyNodeStatus::AwaitingApproval,
                            AsyncSubAgentTaskState::Completed => TopologyNodeStatus::Succeeded,
                            AsyncSubAgentTaskState::Failed
                            | AsyncSubAgentTaskState::TimedOut
                            | AsyncSubAgentTaskState::Cancelled => TopologyNodeStatus::Failed,
                        };
                        let role_badge: String = if sub.get_role().trim().is_empty() {
                            t(loc, I18N_KEY_COMMON_SUBAGENT).to_string()
                        } else {
                            sub.get_role().trim().to_string()
                        };
                        let is_failed: bool = st == TopologyNodeStatus::Failed;
                        let preview_src: &str = if !sub.get_error().trim().is_empty() {
                            sub.get_error().as_str()
                        } else if !sub.get_output().trim().is_empty() {
                            sub.get_output().as_str()
                        } else {
                            sub.get_brief().as_str()
                        };
                        let preview: String =
                            truncate_topology_text(preview_src, CHAT_TOPOLOGY_PREVIEW_MAX_CHARS);
                        if let Some(existing) = node_map.get_mut(&nid) {
                            let next_calls: usize = existing.get_call_count().saturating_add(1);
                            let next_failed: usize = existing
                                .get_failed_count()
                                .saturating_add(usize::from(is_failed));
                            let next_dur: u64 = existing
                                .get_total_duration_ms()
                                .saturating_add(sub.get_duration_ms());
                            let next_st: TopologyNodeStatus =
                                merge_topology_status(existing.get_status(), st);
                            let _: &mut AgentTopologyNode = existing
                                .set_status(next_st)
                                .set_call_count(next_calls)
                                .set_failed_count(next_failed)
                                .set_total_duration_ms(next_dur)
                                .set_latest_target(sub.get_task_id().clone())
                                .set_latest_preview(preview);
                        } else {
                            let mut node: AgentTopologyNode = AgentTopologyNode::new(
                                nid.clone(),
                                raw_name,
                                role_badge.clone(),
                                TopologyNodeLayer::AgentPeer,
                                st,
                            );
                            let _: &mut AgentTopologyNode = node
                                .set_call_count(1)
                                .set_failed_count(usize::from(is_failed))
                                .set_total_duration_ms(sub.get_duration_ms())
                                .set_latest_target(sub.get_task_id().clone())
                                .set_latest_preview(preview);
                            let _: Option<AgentTopologyNode> = node_map.insert(nid.clone(), node);
                        }
                        upsert_topology_edge(
                            &mut edge_map,
                            CHAT_TOPOLOGY_NODE_COORDINATOR,
                            &nid,
                            st == TopologyNodeStatus::Running,
                            is_failed,
                            sub.get_duration_ms(),
                            &role_badge,
                        );
                    }
                    if let ThreadExecutionTarget::RemotePc { pc_id, pc_name } = active_target {
                        let nid: String = format!(
                            "{CHAT_TOPOLOGY_PREFIX_REMOTE}{}",
                            sanitize_topology_slug(&pc_id)
                        );
                        let label: String = if pc_name.trim().is_empty() {
                            pc_id.clone()
                        } else {
                            pc_name.trim().to_string()
                        };
                        let remote_role: &str = t(loc, I18N_KEY_COMMON_REMOTE_PC);
                        if !node_map.contains_key(&nid) {
                            let mut node: AgentTopologyNode = AgentTopologyNode::new(
                                nid.clone(),
                                label,
                                remote_role.to_string(),
                                TopologyNodeLayer::AgentPeer,
                                TopologyNodeStatus::Succeeded,
                            );
                            let _: &mut AgentTopologyNode =
                                node.set_call_count(1).set_latest_target(pc_id);
                            let _: Option<AgentTopologyNode> = node_map.insert(nid.clone(), node);
                        }
                        upsert_topology_edge(
                            &mut edge_map,
                            CHAT_TOPOLOGY_NODE_COORDINATOR,
                            &nid,
                            false,
                            false,
                            0,
                            remote_role,
                        );
                    }
                    state
                        .get_scheduled_tasks()
                        .with_ref(|schedules: &Vec<ScheduledAgentTask>| {
                            for task in schedules
                                .iter()
                                .filter(|t: &&ScheduledAgentTask| t.get_enabled())
                            {
                                let nid: String = format!(
                                    "{CHAT_TOPOLOGY_PREFIX_SCHEDULE}{}",
                                    sanitize_topology_slug(task.get_id())
                                );
                                let label: String = if task.get_name().trim().is_empty() {
                                    task.get_id().clone()
                                } else {
                                    task.get_name().trim().to_string()
                                };
                                let st: TopologyNodeStatus = if task.get_run_count() > 0 {
                                    TopologyNodeStatus::Succeeded
                                } else {
                                    TopologyNodeStatus::Idle
                                };
                                if !node_map.contains_key(&nid) {
                                    let interval_text: String =
                                        task.get_interval_secs().to_string();
                                    let interval_lbl: String = t_replace(
                                        loc,
                                        I18N_KEY_COMMON_EVERY_SECONDS,
                                        &[(I18N_PH_COUNT, interval_text.as_str())],
                                    );
                                    let mut node: AgentTopologyNode = AgentTopologyNode::new(
                                        nid.clone(),
                                        label,
                                        t(loc, I18N_KEY_COMMON_SCHEDULE).to_string(),
                                        TopologyNodeLayer::AgentPeer,
                                        st,
                                    );
                                    let _: &mut AgentTopologyNode = node
                                        .set_call_count(task.get_run_count() as usize)
                                        .set_latest_target(interval_lbl)
                                        .set_latest_preview(truncate_topology_text(
                                            task.get_prompt(),
                                            CHAT_TOPOLOGY_PREVIEW_MAX_CHARS,
                                        ));
                                    let _: Option<AgentTopologyNode> =
                                        node_map.insert(nid.clone(), node);
                                }
                                let edge_lbl: String = format!("{}s", task.get_interval_secs());
                                upsert_topology_edge(
                                    &mut edge_map,
                                    CHAT_TOPOLOGY_NODE_COORDINATOR,
                                    &nid,
                                    false,
                                    false,
                                    0,
                                    &edge_lbl,
                                );
                            }
                        });
                    for mcp in state.loaded_mcp_summaries().into_iter().take(6) {
                        let slug: String = sanitize_topology_slug(mcp.get_name());
                        let nid: String = format!("{CHAT_TOPOLOGY_PREFIX_MCP}{slug}");
                        if !node_map.contains_key(&nid) {
                            let mcp_role: &str = t(loc, I18N_KEY_INSPECTOR_FILTER_MCP);
                            let mut node: AgentTopologyNode = AgentTopologyNode::new(
                                nid.clone(),
                                mcp.get_name().clone(),
                                mcp_role.to_string(),
                                TopologyNodeLayer::ToolDomain,
                                TopologyNodeStatus::Idle,
                            );
                            let _: &mut AgentTopologyNode =
                                node.set_latest_target(mcp.get_endpoint().clone());
                            let _: Option<AgentTopologyNode> = node_map.insert(nid.clone(), node);
                            upsert_topology_edge(
                                &mut edge_map,
                                CHAT_TOPOLOGY_NODE_COORDINATOR,
                                &nid,
                                false,
                                false,
                                0,
                                mcp_role,
                            );
                        }
                    }
                    for skill in state
                        .loaded_skill_summaries()
                        .into_iter()
                        .filter(|s: &LoadedSkillSummary| s.get_active())
                        .take(6)
                    {
                        let slug: String = sanitize_topology_slug(skill.get_name());
                        let nid: String = format!("{CHAT_TOPOLOGY_PREFIX_SKILL}{slug}");
                        if !node_map.contains_key(&nid) {
                            let skill_role: &str = t(loc, I18N_KEY_COMMON_SKILL);
                            let mut node: AgentTopologyNode = AgentTopologyNode::new(
                                nid.clone(),
                                skill.get_name().clone(),
                                skill_role.to_string(),
                                TopologyNodeLayer::ToolDomain,
                                TopologyNodeStatus::Succeeded,
                            );
                            let _: &mut AgentTopologyNode =
                                node.set_latest_preview(truncate_topology_text(
                                    skill.get_description(),
                                    CHAT_TOPOLOGY_PREVIEW_MAX_CHARS,
                                ));
                            let _: Option<AgentTopologyNode> = node_map.insert(nid.clone(), node);
                            upsert_topology_edge(
                                &mut edge_map,
                                CHAT_TOPOLOGY_NODE_COORDINATOR,
                                &nid,
                                false,
                                false,
                                0,
                                skill_role,
                            );
                        }
                    }
                    state
                        .get_plugin_snapshots()
                        .with_ref(|plugins: &Vec<PluginStatusSnapshot>| {
                            for plug in plugins
                                .iter()
                                .filter(|p: &&PluginStatusSnapshot| {
                                    p.get_enabled() && p.get_can_uninstall()
                                })
                                .take(6)
                            {
                                let plug_id: &str = plug.get_manifest().get_id().as_str();
                                let slug: String = sanitize_topology_slug(plug_id);
                                let nid: String = format!("{CHAT_TOPOLOGY_PREFIX_PLUGIN}{slug}");
                                if !node_map.contains_key(&nid) {
                                    let plug_role: &str = t(loc, I18N_KEY_COMMON_PLUGIN);
                                    let plug_label: String = localized_plugin_name(
                                        loc,
                                        plug_id,
                                        plug.get_manifest().get_name(),
                                    );
                                    let mut node: AgentTopologyNode = AgentTopologyNode::new(
                                        nid.clone(),
                                        plug_label,
                                        plug_role.to_string(),
                                        TopologyNodeLayer::ToolDomain,
                                        TopologyNodeStatus::Idle,
                                    );
                                    let _: &mut AgentTopologyNode =
                                        node.set_latest_target(plug_id.to_string());
                                    let _: Option<AgentTopologyNode> =
                                        node_map.insert(nid.clone(), node);
                                    upsert_topology_edge(
                                        &mut edge_map,
                                        CHAT_TOPOLOGY_NODE_COORDINATOR,
                                        &nid,
                                        false,
                                        false,
                                        0,
                                        plug_role,
                                    );
                                }
                            }
                        });
                    position_topology_graph(node_map, edge_map, live_active)
                })
            })
        })
    })
}

/// Computes the exact minimum 2D canvas size in logical pixels required to render all layered DAG topology cards with guaranteed non-overlapping gaps (`CHAT_TOPOLOGY_H_GAP_PX >= 24px`, `CHAT_TOPOLOGY_V_GAP_PX >= 36px`).
///
/// # Arguments
///
/// - `&AgentCallTopologyGraph` - Active topology graph snapshot.
/// - `f32` - Minimum preferred canvas width in logical pixels.
/// - `f32` - Minimum preferred canvas height in logical pixels.
///
/// # Returns
///
/// - `Size` - Exact non-overlapping canvas dimensions suitable for 2D scrolling.
#[must_use]
pub(crate) fn compute_topology_dag_canvas_size(
    graph: &AgentCallTopologyGraph,
    min_w: f32,
    min_h: f32,
) -> Size {
    let mut c0: usize = 0;
    let mut c1: usize = 0;
    let mut c2: usize = 0;
    for node in graph.get_nodes().iter() {
        match node.get_layer() {
            TopologyNodeLayer::Coordinator => c0 = c0.saturating_add(1),
            TopologyNodeLayer::AgentPeer => c1 = c1.saturating_add(1),
            TopologyNodeLayer::ToolDomain => c2 = c2.saturating_add(1),
        }
    }
    let active_layers: usize =
        (usize::from(c0 > 0) + usize::from(c1 > 0) + usize::from(c2 > 0)).max(1);
    let max_cols: usize = c0.max(c1).max(c2).max(1);
    let req_w: f32 = CHAT_TOPOLOGY_CANVAS_PAD_X_PX * 2.0
        + (max_cols as f32) * CHAT_TOPOLOGY_CARD_W_PX
        + ((max_cols.saturating_sub(1)) as f32) * CHAT_TOPOLOGY_H_GAP_PX;
    let req_h: f32 = CHAT_TOPOLOGY_CANVAS_PAD_Y_PX * 2.0
        + 14.0
        + (active_layers as f32) * CHAT_TOPOLOGY_NODE_H_PX
        + ((active_layers.saturating_sub(1)) as f32) * CHAT_TOPOLOGY_V_GAP_PX;
    Size::new(req_w.max(min_w), req_h.max(min_h))
}

/// Computes deterministic, mathematically guaranteed zero-overlap card rectangles for every node in `graph` within `bounds`.
///
/// # Arguments
///
/// - `&AgentCallTopologyGraph` - Active topology graph snapshot.
/// - `Rect` - Target canvas rectangle in logical pixels (sized at least to [`compute_topology_dag_canvas_size`]).
///
/// # Returns
///
/// - `BTreeMap<String, Rect>` - Exact pixel rectangle for each node ID with `H_GAP >= 28px` and `V_GAP >= 44px`.
#[must_use]
pub(crate) fn compute_topology_dag_layout(
    graph: &AgentCallTopologyGraph,
    bounds: Rect,
) -> BTreeMap<String, Rect> {
    let mut bands: [Vec<&AgentTopologyNode>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for node in graph.get_nodes().iter() {
        match node.get_layer() {
            TopologyNodeLayer::Coordinator => bands[0].push(node),
            TopologyNodeLayer::AgentPeer => bands[1].push(node),
            TopologyNodeLayer::ToolDomain => bands[2].push(node),
        }
    }
    let active_bands: Vec<Vec<&AgentTopologyNode>> = bands
        .into_iter()
        .filter(|b: &Vec<&AgentTopologyNode>| !b.is_empty())
        .collect();
    let start_y: f32 = bounds.get_y() + CHAT_TOPOLOGY_CANVAS_PAD_Y_PX + 14.0;
    let mut out: BTreeMap<String, Rect> = BTreeMap::new();
    for (row_idx, band) in active_bands.into_iter().enumerate() {
        let count: usize = band.len().max(1);
        let row_w: f32 = (count as f32) * CHAT_TOPOLOGY_CARD_W_PX
            + ((count.saturating_sub(1)) as f32) * CHAT_TOPOLOGY_H_GAP_PX;
        let start_x: f32 = bounds.get_x()
            + ((bounds.get_width() - row_w) * 0.5).max(CHAT_TOPOLOGY_CANVAS_PAD_X_PX);
        let y: f32 =
            start_y + (row_idx as f32) * (CHAT_TOPOLOGY_NODE_H_PX + CHAT_TOPOLOGY_V_GAP_PX);
        for (col_idx, node) in band.into_iter().enumerate() {
            let x: f32 =
                start_x + (col_idx as f32) * (CHAT_TOPOLOGY_CARD_W_PX + CHAT_TOPOLOGY_H_GAP_PX);
            let _: Option<Rect> = out.insert(
                node.get_id().clone(),
                Rect::new(x, y, CHAT_TOPOLOGY_CARD_W_PX, CHAT_TOPOLOGY_NODE_H_PX),
            );
        }
    }
    out
}

/// Computes the exact pixel bounding rectangle of a topology node card within `bounds`.
///
/// # Arguments
///
/// - `&AgentTopologyNode` - Positioned topology node with normalized `(norm_x, norm_y)`.
/// - `Rect` - Canvas bounds in logical pixels.
///
/// # Returns
///
/// - `Rect` - Non-clipping card rectangle inside `bounds`.
#[must_use]
pub(crate) fn compute_topology_node_rect(node: &AgentTopologyNode, bounds: Rect) -> Rect {
    let inner_w: f32 = (bounds.get_width() - CHAT_TOPOLOGY_CANVAS_PAD_X_PX * 2.0).max(80.0);
    let inner_h: f32 = (bounds.get_height() - CHAT_TOPOLOGY_CANVAS_PAD_Y_PX * 2.0).max(60.0);
    let card_w: f32 = AgentSafeSync::clamp_f32(
        inner_w * 0.28,
        CHAT_TOPOLOGY_NODE_MIN_W_PX,
        CHAT_TOPOLOGY_NODE_MAX_W_PX,
    );
    let card_h: f32 = CHAT_TOPOLOGY_NODE_H_PX;
    let cx: f32 = bounds.get_x() + CHAT_TOPOLOGY_CANVAS_PAD_X_PX + node.get_norm_x() * inner_w;
    let cy: f32 = bounds.get_y() + CHAT_TOPOLOGY_CANVAS_PAD_Y_PX + node.get_norm_y() * inner_h;
    let min_x: f32 = bounds.get_x() + 4.0;
    let max_x: f32 = (bounds.get_x() + bounds.get_width() - card_w - 4.0).max(min_x);
    let min_y: f32 = bounds.get_y() + 4.0;
    let max_y: f32 = (bounds.get_y() + bounds.get_height() - card_h - 4.0).max(min_y);
    let x: f32 = AgentSafeSync::clamp_f32(cx - card_w * 0.5, min_x, max_x);
    let y: f32 = AgentSafeSync::clamp_f32(cy - card_h * 0.5, min_y, max_y);
    Rect::new(x, y, card_w, card_h)
}

/// Computes a fast structural fingerprint of topology node IDs and layers for DAG layout caching.
///
/// # Arguments
///
/// - `&AgentCallTopologyGraph` - Active topology graph snapshot.
///
/// # Returns
///
/// - `u64` - Deterministic 64-bit structural fingerprint covering node order, IDs, and layers.
#[must_use]
fn topology_dag_layout_fingerprint(graph: &AgentCallTopologyGraph) -> u64 {
    let mut hasher: DefaultHasher = DefaultHasher::new();
    graph.get_nodes().len().hash(&mut hasher);
    for node in graph.get_nodes().iter() {
        node.get_id().hash(&mut hasher);
        let layer_disc: u8 = match node.get_layer() {
            TopologyNodeLayer::Coordinator => 0,
            TopologyNodeLayer::AgentPeer => 1,
            TopologyNodeLayer::ToolDomain => 2,
        };
        layer_disc.hash(&mut hasher);
    }
    hasher.finish()
}

/// Packs canvas bounds into bit-exact `[x, y, width, height]` key components for layout cache comparison.
///
/// # Arguments
///
/// - `Rect` - Canvas logical bounds.
///
/// # Returns
///
/// - `[u32; 4]` - IEEE-754 bit patterns for `(x, y, width, height)`.
#[must_use]
fn topology_bounds_cache_key(bounds: Rect) -> [u32; 4] {
    [
        bounds.get_x().to_bits(),
        bounds.get_y().to_bits(),
        bounds.get_width().to_bits(),
        bounds.get_height().to_bits(),
    ]
}

/// Borrows the cached DAG layout for `(graph, bounds)` without reallocating on repeat hits, recomputing only when structure or bounds change.
///
/// # Arguments
///
/// - `&AgentCallTopologyGraph` - Active topology graph snapshot.
/// - `Rect` - Canvas bounds in logical pixels.
/// - `VisitFn` - Closure receiving the cached `&BTreeMap<String, Rect>` layout map.
///
/// # Returns
///
/// - `Out` - Return value produced by `visit`.
fn with_cached_topology_dag_layout<Out, VisitFn>(
    graph: &AgentCallTopologyGraph,
    bounds: Rect,
    visit: VisitFn,
) -> Out
where
    VisitFn: FnOnce(&BTreeMap<String, Rect>) -> Out,
{
    let fp: u64 = topology_dag_layout_fingerprint(graph);
    let bkey: [u32; 4] = topology_bounds_cache_key(bounds);
    TOPOLOGY_DAG_LAYOUT_CACHE.with(|cell: &RefCell<Option<TopologyDagLayoutCacheEntry>>| {
        if let Ok(mut slot) = cell.try_borrow_mut() {
            let hit: bool = slot.as_ref().is_some_and(
                |&(cached_fp, cached_bkey, _): &TopologyDagLayoutCacheEntry| {
                    cached_fp == fp && cached_bkey == bkey
                },
            );
            let entry: &TopologyDagLayoutCacheEntry = if hit {
                match slot.as_ref() {
                    Some(cached) => cached,
                    None => slot.insert((fp, bkey, compute_topology_dag_layout(graph, bounds))),
                }
            } else {
                slot.insert((fp, bkey, compute_topology_dag_layout(graph, bounds)))
            };
            visit(&entry.2)
        } else {
            let uncached: BTreeMap<String, Rect> = compute_topology_dag_layout(graph, bounds);
            visit(&uncached)
        }
    })
}

/// Resolves which topology node card contains `point` within the painted canvas `bounds`.
///
/// # Arguments
///
/// - `&AgentCallTopologyGraph` - Active topology graph snapshot.
/// - `Rect` - Canvas bounds in logical pixels.
/// - `Point` - Click or pointer coordinates in the same coordinate space as `bounds`.
///
/// # Returns
///
/// - `Option<String>` - Matching node identifier when a node card was clicked.
#[must_use]
pub(crate) fn hit_test_topology_node(
    graph: &AgentCallTopologyGraph,
    bounds: Rect,
    point: Point,
) -> Option<String> {
    let px: f32 = point.get_x();
    let py: f32 = point.get_y();
    with_cached_topology_dag_layout(graph, bounds, |layout: &BTreeMap<String, Rect>| {
        for node in graph.get_nodes().iter() {
            let r: Rect = layout
                .get(node.get_id().as_str())
                .copied()
                .unwrap_or_else(|| compute_topology_node_rect(node, bounds));
            let inside_x: bool = px >= r.get_x() && px <= r.get_x() + r.get_width();
            let inside_y: bool = py >= r.get_y() && py <= r.get_y() + r.get_height();
            if inside_x && inside_y {
                return Some(node.get_id().clone());
            }
        }
        None
    })
}

/// Resolves the theme-tokenized indicator color for a [`TopologyNodeStatus`].
///
/// # Arguments
///
/// - `TopologyNodeStatus` - Node execution status.
/// - `ThemePalette` - Active theme palette.
///
/// # Returns
///
/// - `Color` - Indicator color matching the node status.
#[must_use]
fn topology_status_color(status: TopologyNodeStatus, pal: ThemePalette) -> Color {
    match status {
        TopologyNodeStatus::Running => pal.get_primary(),
        TopologyNodeStatus::Succeeded => pal.get_success(),
        TopologyNodeStatus::AwaitingApproval => pal.get_warning(),
        TopologyNodeStatus::Failed => pal.get_destructive(),
        TopologyNodeStatus::Idle => pal.get_muted_foreground(),
    }
}

/// Paints the layered directed Agent Call Topology Graph onto an `euv` GPU [`DisplayList`] with strict text shielding and zero graphic-text overlap.
///
/// # Arguments
///
/// - `&AgentCallTopologyGraph` - Active graph snapshot to draw.
/// - `Option<&str>` - Currently selected node identifier for edge/card highlighting.
/// - `Rect` - Target canvas logical bounds.
/// - `&mut DisplayList` - Target GPU vector display list.
/// - `ThemePalette` - Active theme palette.
fn paint_agent_call_topology_canvas(
    graph: &AgentCallTopologyGraph,
    selected_id: Option<&str>,
    bounds: Rect,
    dl: &mut DisplayList,
    pal: ThemePalette,
) {
    if bounds.get_width() < 24.0 || bounds.get_height() < 24.0 {
        return;
    }
    dl.push(DrawCommand::PushClip(bounds));
    let bg_radius: CornerRadius = CornerRadius::all(8.0);
    dl.push(DrawCommand::FillRoundedRect {
        rect: bounds,
        color: pal.get_background(),
        radius: bg_radius,
        border: Border::new(1.0, pal.get_border()),
    });
    with_cached_topology_dag_layout(graph, bounds, |dag_layout: &BTreeMap<String, Rect>| {
        for edge in graph.get_edges().iter() {
            let (Some(from_r), Some(to_r)) = (
                dag_layout.get(edge.get_from_id().as_str()).copied(),
                dag_layout.get(edge.get_to_id().as_str()).copied(),
            ) else {
                continue;
            };
            let from_cx: f32 = from_r.get_x() + from_r.get_width() * 0.5;
            let from_cy: f32 = from_r.get_y() + from_r.get_height() * 0.5;
            let to_cx: f32 = to_r.get_x() + to_r.get_width() * 0.5;
            let to_cy: f32 = to_r.get_y() + to_r.get_height() * 0.5;
            let same_row: bool = (to_cy - from_cy).abs() < 12.0;
            let (start_pt, end_pt): (Point, Point) = if same_row {
                if to_cx >= from_cx {
                    (
                        Point::new(from_r.get_x() + from_r.get_width(), from_cy),
                        Point::new(to_r.get_x() - 2.0, to_cy),
                    )
                } else {
                    (
                        Point::new(from_r.get_x(), from_cy),
                        Point::new(to_r.get_x() + to_r.get_width() + 2.0, to_cy),
                    )
                }
            } else if to_cy > from_cy {
                (
                    Point::new(from_cx, from_r.get_y() + from_r.get_height()),
                    Point::new(to_cx, to_r.get_y() - 2.0),
                )
            } else {
                (
                    Point::new(from_cx, from_r.get_y()),
                    Point::new(to_cx, to_r.get_y() + to_r.get_height() + 2.0),
                )
            };
            let is_selected_edge: bool = selected_id.is_some_and(|sel: &str| {
                sel == edge.get_from_id().as_str() || sel == edge.get_to_id().as_str()
            });
            let edge_color: Color = if edge.get_active_running() {
                pal.get_primary()
            } else if edge.get_failed_count() > 0 {
                pal.get_destructive()
            } else if is_selected_edge {
                pal.get_primary()
            } else {
                pal.get_muted_foreground().with_alpha(150)
            };
            let stroke_w: f32 = if edge.get_active_running() || is_selected_edge {
                2.2
            } else {
                1.4
            };
            dl.push(DrawCommand::Line {
                from: start_pt,
                to: end_pt,
                color: edge_color,
                width: stroke_w,
            });
            let dx: f32 = end_pt.get_x() - start_pt.get_x();
            let dy: f32 = end_pt.get_y() - start_pt.get_y();
            let len: f32 = (dx * dx + dy * dy).sqrt().max(1.0);
            let ux: f32 = dx / len;
            let uy: f32 = dy / len;
            let arrow_len: f32 = 6.5;
            let arrow_half_w: f32 = 3.5;
            let base_x: f32 = end_pt.get_x() - ux * arrow_len;
            let base_y: f32 = end_pt.get_y() - uy * arrow_len;
            let perp_x: f32 = -uy * arrow_half_w;
            let perp_y: f32 = ux * arrow_half_w;
            dl.push(DrawCommand::Triangle {
                p0: end_pt,
                p1: Point::new(base_x + perp_x, base_y + perp_y),
                p2: Point::new(base_x - perp_x, base_y - perp_y),
                color: edge_color,
            });
        }
        let card_radius: CornerRadius = CornerRadius::all(7.0);
        for node in graph.get_nodes().iter() {
            let card_r: Rect = dag_layout
                .get(node.get_id().as_str())
                .copied()
                .unwrap_or_else(|| compute_topology_node_rect(node, bounds));
            let is_selected: bool = selected_id == Some(node.get_id().as_str());
            let st_col: Color = topology_status_color(node.get_status(), pal);
            let border_col: Color = if is_selected {
                pal.get_primary()
            } else if matches!(
                node.get_status(),
                TopologyNodeStatus::Running | TopologyNodeStatus::Failed
            ) {
                st_col
            } else {
                pal.get_border()
            };
            let border_w: f32 = if is_selected { 2.0 } else { 1.0 };
            dl.push(DrawCommand::FillRoundedRect {
                rect: card_r,
                color: pal.get_card(),
                radius: card_radius,
                border: Border::new(border_w, border_col),
            });
            let dot_cx: f32 = card_r.get_x() + 10.0;
            let dot_cy: f32 = card_r.get_y() + card_r.get_height() * 0.5;
            dl.push(DrawCommand::Circle {
                center: Point::new(dot_cx, dot_cy),
                radius: 3.5,
                color: st_col,
            });
            let text_x: f32 = card_r.get_x() + 19.0;
            let text_w: f32 = (card_r.get_width() - 24.0).max(20.0);
            let mut title_style: TextStyle = TextStyle::default();
            let _: &mut TextStyle = title_style
                .set_font_size(10.5)
                .set_weight(FontWeight::SemiBold)
                .set_color(pal.get_foreground())
                .set_overflow(TextOverflow::Ellipsis);
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(text_x, card_r.get_y() + 4.0, text_w, 13.0),
                text: node
                    .get_label()
                    .trim()
                    .replace(['\r', '\n'], CHAT_VOICE_NOTICE_LINE_SEP),
                style: title_style,
            });
            let role: &str = node.get_role_badge().trim();
            let meta_raw: String = if node.get_call_count() > 0 {
                format!("{} ({})", role, node.get_call_count())
            } else {
                role.to_owned()
            };
            let meta_str: String = if meta_raw.contains(['\r', '\n']) {
                meta_raw.replace(['\r', '\n'], CHAT_VOICE_NOTICE_LINE_SEP)
            } else {
                meta_raw
            };
            let mut meta_style: TextStyle = TextStyle::default();
            let _: &mut TextStyle = meta_style
                .set_font_size(9.0)
                .set_color(pal.get_muted_foreground())
                .set_overflow(TextOverflow::Ellipsis);
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(text_x, card_r.get_y() + 20.0, text_w, 12.0),
                text: meta_str,
                style: meta_style,
            });
        }
    });
    dl.push(DrawCommand::PopClip);
}

/// Mounts a stably-retained GPU-vector Agent Call Topology canvas supporting flicker-free in-place repaints strictly when graph data, selection, or theme changes, plus optional 2D pointer drag-to-pan scrolling when `scroll_style` is `Some(...)`.
///
/// # Arguments
///
/// - `AgentCallTopologyGraph` - Initial topology graph snapshot to display immediately.
/// - `&AgentClientState` - Shared reactive client state backing node selection.
/// - `Memo<AgentCallTopologyGraph>` - Deduplicated reactive topology graph memo (`PartialEq`-guarded).
/// - `Size` - Minimum logical canvas dimensions (`width`, `height`) in pixels.
/// - `Option<Style>` - Optional scroll viewport container style (`Some` in fullscreen preview for 2D pan/scroll, `None` inline to avoid nested scroll regions).
/// - `(bool, Option<Signal<bool>>)` - `(fill_viewport, active_gate)` where `fill_viewport` stretches the canvas in fullscreen and `active_gate` suspends background repaints when hidden.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Stably-mounted `(root_node, canvas_node)` handles.
#[must_use]
fn mount_live_topology_viewport(
    initial_graph: AgentCallTopologyGraph,
    state: &AgentClientState,
    graph_memo: Memo<AgentCallTopologyGraph>,
    min_canvas_size: Size,
    scroll_style_opt: Option<Style>,
    viewport_cfg: (bool, Option<Signal<bool>>),
    tokens: ThemeTokens,
) -> (NodeId, NodeId) {
    let (fill_viewport, active_gate): (bool, Option<Signal<bool>>) = viewport_cfg;
    let min_canvas_w: f32 = min_canvas_size.get_width();
    let min_canvas_h: f32 = min_canvas_size.get_height();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let loc: AppLocale = state.active_locale_untracked();
    let selected_topo_sig: Signal<Option<String>> = state.get_selected_topology_node_id();
    let init_sel: Option<String> = selected_topo_sig.get_untracked();
    let shared_graph: Rc<RefCell<AgentCallTopologyGraph>> =
        Rc::new(RefCell::new(initial_graph.clone()));
    let shared_sel: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(init_sel));
    let dag_size: Size =
        compute_topology_dag_canvas_size(&initial_graph, min_canvas_w, min_canvas_h);
    let last_dag_size: Rc<Cell<(f32, f32)>> =
        Rc::new(Cell::new((dag_size.get_width(), dag_size.get_height())));
    let last_theme_key: Rc<Cell<ThemeKey>> = Rc::new(Cell::new(init_tok.key()));
    let is_scrollable: bool = scroll_style_opt.is_some();
    let canvas_style: Style = style! {
        Width::Size(Length::Number(dag_size.get_width()))
        Height::Size(Length::Number(dag_size.get_height()))
        Interact::Cursor(if is_scrollable { CursorIcon::Grab } else { CursorIcon::Pointer })
        Flex::Shrink(FlexFactor::None)
    };
    let graph_paint: Rc<RefCell<AgentCallTopologyGraph>> = Rc::clone(&shared_graph);
    let sel_paint: Rc<RefCell<Option<String>>> = Rc::clone(&shared_sel);
    let paint_graph = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let (Ok(g_ref), Ok(s_ref)) = (graph_paint.try_borrow(), sel_paint.try_borrow()) else {
            return;
        };
        paint_agent_call_topology_canvas(&g_ref, s_ref.as_deref(), bounds, dl, cur_pal);
    };
    let canvas_a11y: String = t(loc, I18N_KEY_CHAT_TOPOLOGY_CANVAS_A11Y).to_string();
    let mut canvas_node: NodeId = NodeId::default();
    let root_node: NodeId = if let Some(scroll_style) = scroll_style_opt {
        view! {
            scroll {
                style: scroll_style
                canvas {
                    node_ref: canvas_node
                    style: canvas_style
                    role: A11yRole::Group
                    a11y_label: canvas_a11y
                    painter: paint_graph
                }
            }
        }
    } else {
        let direct: NodeId = view! {
            canvas {
                style: canvas_style
                role: A11yRole::Group
                a11y_label: canvas_a11y
                painter: paint_graph
            }
        };
        canvas_node = direct;
        direct
    };
    let mut ctx: Context = Context::current();
    if is_scrollable {
        let scroll_node: NodeId = root_node;
        let drag_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drag_moved: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drag_start_pt: Rc<Cell<Point>> = Rc::new(Cell::new(Point::default()));
        let drag_start_scroll: Rc<Cell<Point>> = Rc::new(Cell::new(Point::default()));
        let scene_down: SceneHandle = ctx.get_scene().clone();
        let da_down: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let dm_down: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        let dp_down: Rc<Cell<Point>> = Rc::clone(&drag_start_pt);
        let ds_down: Rc<Cell<Point>> = Rc::clone(&drag_start_scroll);
        ctx.on_pointer_down(canvas_node, move |ev: &Event| {
            if let EventKind::PointerDown(pt) = ev.get_kind() {
                let cur_scroll: Point = scene_down.with_read(
                    |tree: &SceneTree| {
                        tree.get_node(scroll_node)
                            .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                            .unwrap_or_default()
                    },
                    Point::default(),
                );
                da_down.set(true);
                dm_down.set(false);
                dp_down.set(*pt);
                ds_down.set(cur_scroll);
            }
        });
        let scene_move: SceneHandle = ctx.get_scene().clone();
        let da_move: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let dm_move: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        let dp_move: Rc<Cell<Point>> = Rc::clone(&drag_start_pt);
        let ds_move: Rc<Cell<Point>> = Rc::clone(&drag_start_scroll);
        ctx.on_pointer_move(canvas_node, move |ev: &Event| {
            if !da_move.get() {
                return;
            }
            if let EventKind::PointerMove(pt) = ev.get_kind() {
                let start_pt: Point = dp_move.get();
                let dx: f32 = pt.get_x() - start_pt.get_x();
                let dy: f32 = pt.get_y() - start_pt.get_y();
                if !dm_move.get() && dx.hypot(dy) > 6.0 {
                    dm_move.set(true);
                }
                if dm_move.get() {
                    let start_scroll: Point = ds_move.get();
                    scene_move.with_write(
                        |tree: &mut SceneTree| {
                            let (max_x, max_y): (f32, f32) = tree
                                .get_node(scroll_node)
                                .map(|n: &SceneNode| {
                                    let lb: LayoutBox = n.get_layout_box();
                                    (
                                        (lb.get_content_size().get_width()
                                            - lb.get_content_bounds().get_width())
                                        .max(0.0),
                                        (lb.get_content_size().get_height()
                                            - lb.get_content_bounds().get_height())
                                        .max(0.0),
                                    )
                                })
                                .unwrap_or((0.0, 0.0));
                            let next_x: f32 = (start_scroll.get_x() - dx).clamp(0.0, max_x);
                            let next_y: f32 = (start_scroll.get_y() - dy).clamp(0.0, max_y);
                            tree.set_scroll_offset(scroll_node, Point::new(next_x, next_y));
                        },
                        (),
                    );
                }
            }
        });
        let scene_up: SceneHandle = ctx.get_scene().clone();
        let da_up: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let dm_up: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        let graph_hit: Rc<RefCell<AgentCallTopologyGraph>> = Rc::clone(&shared_graph);
        let st_hit: AgentClientState = state.clone();
        ctx.on_pointer_up(canvas_node, move |ev: &Event| {
            let was_active: bool = da_up.replace(false);
            let was_dragged: bool = dm_up.replace(false);
            if was_active
                && !was_dragged
                && let EventKind::PointerUp(pt) = ev.get_kind()
            {
                let bounds_opt: Option<Rect> = scene_up.with_read(
                    |tree: &SceneTree| tree.node_screen_bounds(canvas_node),
                    None,
                );
                if let Some(bounds) = bounds_opt {
                    let hit_id: Option<String> = graph_hit.try_borrow().ok().and_then(
                        |g_ref: Ref<'_, AgentCallTopologyGraph>| {
                            hit_test_topology_node(&g_ref, bounds, *pt)
                        },
                    );
                    if hit_id.is_some() {
                        st_hit.select_topology_node(hit_id);
                    }
                }
            }
        });
        let da_cancel: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let dm_cancel: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        ctx.on_pointer_cancel(canvas_node, move |_: &Event| {
            da_cancel.set(false);
            dm_cancel.set(false);
        });
    } else {
        let scene_hit: SceneHandle = ctx.get_scene().clone();
        let graph_hit: Rc<RefCell<AgentCallTopologyGraph>> = Rc::clone(&shared_graph);
        let st_hit: AgentClientState = state.clone();
        ctx.on_pointer_down(canvas_node, move |ev: &Event| {
            if let EventKind::PointerDown(pt) = ev.get_kind() {
                let bounds_opt: Option<Rect> = scene_hit.with_read(
                    |tree: &SceneTree| tree.node_screen_bounds(canvas_node),
                    None,
                );
                if let Some(bounds) = bounds_opt {
                    let hit_id: Option<String> = graph_hit.try_borrow().ok().and_then(
                        |g_ref: Ref<'_, AgentCallTopologyGraph>| {
                            hit_test_topology_node(&g_ref, bounds, *pt)
                        },
                    );
                    if hit_id.is_some() {
                        st_hit.select_topology_node(hit_id);
                    }
                }
            }
        });
    }
    let scene_sync: SceneHandle = ctx.get_scene().clone();
    let vp_size_sig: Signal<Size> = ctx.get_viewport_size();
    let first_sync: Cell<bool> = Cell::new(true);
    let prev_memo_graph: RefCell<AgentCallTopologyGraph> =
        RefCell::new(ReactiveRuntime::untracked(|| graph_memo.get()));
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if let Some(gate) = active_gate
                && !gate.get()
            {
                return;
            }
            let next_memo: AgentCallTopologyGraph = graph_memo.get();
            let next_sel: Option<String> = selected_topo_sig.get();
            let next_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let next_key: ThemeKey = next_tok.key();
            let live_vp: Size = if fill_viewport {
                vp_size_sig.get()
            } else {
                Size::default()
            };
            if first_sync.replace(false) {
                return;
            }
            let memo_changed: bool = prev_memo_graph
                .try_borrow()
                .map(|g: Ref<'_, AgentCallTopologyGraph>| *g != next_memo)
                .unwrap_or(false);
            let mut graph_changed: bool = false;
            if memo_changed {
                if let Ok(mut prev_mut) = prev_memo_graph.try_borrow_mut() {
                    *prev_mut = next_memo.clone();
                }
                if let Ok(mut shared_mut) = shared_graph.try_borrow_mut()
                    && *shared_mut != next_memo
                {
                    *shared_mut = next_memo;
                    graph_changed = true;
                }
            }
            let sel_changed: bool = match shared_sel.try_borrow_mut() {
                Ok(mut sel_mut) if *sel_mut != next_sel => {
                    *sel_mut = next_sel;
                    true
                }
                _ => false,
            };
            let theme_changed: bool = last_theme_key.replace(next_key) != next_key;
            let eff_min_w: f32 = if fill_viewport {
                (live_vp.get_width() - SPACE_MD * 2.0).max(min_canvas_w)
            } else {
                min_canvas_w
            };
            let eff_min_h: f32 = if fill_viewport {
                (live_vp.get_height() - 180.0).max(min_canvas_h)
            } else {
                min_canvas_h
            };
            let next_size: Size = match shared_graph.try_borrow() {
                Ok(g_ref) => compute_topology_dag_canvas_size(&g_ref, eff_min_w, eff_min_h),
                Err(_) => return,
            };
            let (prev_w, prev_h): (f32, f32) = last_dag_size.get();
            let size_changed: bool = (next_size.get_width() - prev_w).abs() > 0.5
                || (next_size.get_height() - prev_h).abs() > 0.5;
            if !graph_changed && !sel_changed && !theme_changed && !size_changed {
                return;
            }
            if size_changed {
                last_dag_size.set((next_size.get_width(), next_size.get_height()));
            }
            scene_sync.with_write(
                |tree: &mut SceneTree| {
                    if size_changed && let Some(cnode) = tree.get_node_mut(canvas_node) {
                        let _: &mut LayoutStyle = cnode
                            .get_mut_style()
                            .get_mut_layout()
                            .set_width(Length::Number(next_size.get_width()))
                            .set_height(Length::Number(next_size.get_height()));
                        tree.mark_dirty(canvas_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    } else {
                        tree.mark_dirty(canvas_node, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root_node, sync_scope);
        },
        (),
    );
    (root_node, canvas_node)
}

/// Mounts the real-time GPU-vector Agent Call Topology Graph panel with interactive node selection, smooth drag-to-pan scrolling, and flicker-free in-place repaints.
///
/// # Arguments
///
/// - `&AgentCallTopologyGraph` - Initial topology graph snapshot.
/// - `&AgentClientState` - Shared reactive client state.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted topology graph panel container handle.
#[must_use]
pub(crate) fn render_agent_call_topology_panel(
    graph: &AgentCallTopologyGraph,
    state: &AgentClientState,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let loc: AppLocale = state.active_locale_untracked();
    let st_memo: AgentClientState = state.clone();
    let graph_memo: Memo<AgentCallTopologyGraph> =
        Memo::new(move || build_session_call_topology_for_state(&st_memo));
    let initial_graph: AgentCallTopologyGraph = graph.clone();
    let legend_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(8.0))
        Flex::Shrink(FlexFactor::None)
    };
    let legend_left_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(6.0))
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let legend_text_style: Style = style! {
        Text::Size(Length::Number(10.5))
        Text::Color(pal.get_muted_foreground())
        Flex::Shrink(FlexFactor::None)
    };
    let fs_btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(22.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(0.0, 8.0, 0.0, 8.0))
        Paint::Background(pal.get_muted())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let fs_txt_style: Style = style! {
        Text::Size(Length::Number(10.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(pal.get_foreground())
        Text::Overflow(TextOverflow::Clip)
        Interact::PointerEvents(PointerEvents::None)
    };
    let fs_lbl: String = t(loc, I18N_KEY_TOPOLOGY_FULLSCREEN).to_string();
    let fs_a11y: String = t(loc, I18N_KEY_TOPOLOGY_FULLSCREEN_A11Y).to_string();
    let st_open_fs: AgentClientState = state.clone();
    let fs_btn: NodeId = view! {
        row {
            style: fs_btn_style
            role: A11yRole::Button
            a11y_label: fs_a11y
            on_click: move |_: &Event| {
                st_open_fs.open_topology_fullscreen();
            }
            text {
                style: fs_txt_style
                { fs_lbl }
            }
        }
    };
    let legend_summary: String = format!(
        "{} -> {} -> {}",
        t(loc, I18N_KEY_CHAT_TOPOLOGY_LEGEND_COORDINATOR),
        t(loc, I18N_KEY_CHAT_TOPOLOGY_LEGEND_PEERS),
        t(loc, I18N_KEY_CHAT_TOPOLOGY_LEGEND_TOOLS)
    );
    let mut legend_left: NodeId = NodeId::default();
    let legend_row: NodeId = view! {
        row {
            style: legend_row_style
            row {
                node_ref: legend_left
                style: legend_left_style
                text {
                    style: legend_text_style
                    { legend_summary }
                }
            }
            { fs_btn }
        }
    };
    let init_live_active: bool = initial_graph.get_live_active();
    let live_badge_bg: Color = pal.get_primary();
    let live_badge_fg: Color =
        pal.readable_foreground_with(pal.get_primary_foreground(), live_badge_bg);
    let live_badge_init_style: Style = style! {
        Width::Size(Length::FitContent)
        Text::Size(Length::Number(9.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(live_badge_fg)
        Paint::Background(live_badge_bg)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Space::Padding(Edges::new(2.0, 6.0, 2.0, 6.0))
        Flex::Shrink(FlexFactor::None)
        if init_live_active { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let live_lbl: String = t(loc, I18N_KEY_CHAT_TOPOLOGY_LIVE_BADGE).to_string();
    let live_badge: NodeId = view! {
        text {
            style: live_badge_init_style
            { live_lbl }
        }
    };
    let ctx_lb: Context = Context::current();
    let sc_lb: SceneHandle = ctx_lb.get_scene().clone();
    let first_lb_sync: Cell<bool> = Cell::new(true);
    let init_memo_lb: AgentCallTopologyGraph = ReactiveRuntime::untracked(|| graph_memo.get());
    let (lb_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let memo_g: AgentCallTopologyGraph = graph_memo.get();
            if first_lb_sync.replace(false) && memo_g == init_memo_lb {
                return;
            }
            let active: bool = memo_g.get_live_active();
            sc_lb.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(live_badge) {
                        let next_disp: Display = if active { Display::Flex } else { Display::None };
                        if node.style_ref().get_layout().get_display() != next_disp {
                            let _: &mut LayoutStyle =
                                node.get_mut_style().get_mut_layout().set_display(next_disp);
                            tree.mark_dirty(live_badge, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx_lb.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.append_child(legend_left, live_badge);
            tree.attach_scope(live_badge, lb_scope);
        },
        (),
    );
    let viewport_h: f32 = if is_compact {
        CHAT_TOPOLOGY_CANVAS_H_COMPACT_PX
    } else {
        CHAT_TOPOLOGY_CANVAS_H_PX
    };
    let min_canvas_w: f32 = if is_compact { 260.0 } else { 420.0 };
    let inline_scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Start)
        Flex::Shrink(FlexFactor::None)
        Layout::Overflow(Overflow::Scroll)
    };
    let (canvas_viewport, _): (NodeId, NodeId) = mount_live_topology_viewport(
        initial_graph.clone(),
        state,
        graph_memo,
        Size::new(min_canvas_w, viewport_h),
        Some(inline_scroll_style),
        (false, None),
        tokens,
    );
    let selected_topo_sig: Signal<Option<String>> = state.get_selected_topology_node_id();
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let st_footer: AgentClientState = state.clone();
    let init_footer_graph: AgentCallTopologyGraph = initial_graph;
    let first_footer_run: Cell<bool> = Cell::new(true);
    let init_memo_footer: AgentCallTopologyGraph = ReactiveRuntime::untracked(|| graph_memo.get());
    let build_inline_footer = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let cur_loc: AppLocale = locale_sig.get();
        let memo_graph: AgentCallTopologyGraph = graph_memo.get();
        let selected_id_opt: Option<String> = selected_topo_sig.get();
        let use_initial: bool = first_footer_run.replace(false) && memo_graph == init_memo_footer;
        let cur_graph: &AgentCallTopologyGraph = if use_initial {
            &init_footer_graph
        } else {
            &memo_graph
        };
        let chip_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(4.0))
            Flex::Shrink(FlexFactor::None)
        };
        let chip_row: NodeId = view! {
            row {
                style: chip_row_style
            }
        };
        let mut node_chips: Vec<NodeId> = Vec::with_capacity(cur_graph.get_nodes().len());
        for node in cur_graph.get_nodes().iter() {
            let is_sel: bool = selected_id_opt.as_deref() == Some(node.get_id().as_str());
            let chip_lbl: String = if node.get_call_count() > 0 {
                format!("{} ({})", node.get_label(), node.get_call_count())
            } else {
                node.get_label().clone()
            };
            let nid_click: String = node.get_id().clone();
            let st_chip: AgentClientState = st_footer.clone();
            let chip: NodeId = mount_inspector_mini_chip(
                None,
                &chip_lbl,
                &chip_lbl,
                is_sel,
                live_tok,
                move |_: &Event| {
                    let cur: Option<String> =
                        st_chip.get_selected_topology_node_id().get_untracked();
                    if cur.as_deref() == Some(nid_click.as_str()) {
                        st_chip.select_topology_node(None);
                    } else {
                        st_chip.select_topology_node(Some(nid_click.clone()));
                    }
                },
            );
            node_chips.push(chip);
        }
        let ctx_f: Context = Context::current();
        ctx_f.get_scene().with_write(
            |tree: &mut SceneTree| {
                for chip in node_chips {
                    tree.append_child(chip_row, chip);
                }
            },
            (),
        );
        let detail_node: NodeId = if let Some(sel_id) = selected_id_opt.as_deref()
            && let Some(node) = cur_graph
                .get_nodes()
                .iter()
                .find(|n: &&AgentTopologyNode| n.get_id().as_str() == sel_id)
        {
            let st_col: Color = topology_status_color(node.get_status(), lp);
            let dur_str: String = format_compact_duration_ms(node.get_total_duration_ms());
            let calls_meta: String = t(cur_loc, I18N_KEY_CHAT_TOPOLOGY_DETAIL_CALLS)
                .replace(CHAT_TPL_COUNT, &node.get_call_count().to_string())
                .replace(CHAT_TPL_DURATION, &dur_str);
            let header_meta: String = if node.get_failed_count() > 0 {
                let failed_str: String = t(cur_loc, I18N_KEY_CHAT_TOPOLOGY_DETAIL_FAILED)
                    .replace(CHAT_TPL_FAILED, &node.get_failed_count().to_string());
                format!("{} | {calls_meta} | {failed_str}", node.get_role_badge())
            } else {
                format!("{} | {calls_meta}", node.get_role_badge())
            };
            let detail_card_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(4.0))
                Space::Padding(Edges::all(8.0))
                Paint::Background(lp.get_muted())
                Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
                Paint::Radius(Length::Number(lg.get_radius_sm()))
                Flex::Shrink(FlexFactor::None)
            };
            let detail_hdr_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(6.0))
                Flex::Shrink(FlexFactor::None)
            };
            let dot_style: Style = style! {
                Width::Size(Length::Number(7.0))
                Height::Size(Length::Number(7.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(st_col)
                Flex::Shrink(FlexFactor::None)
            };
            let name_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_foreground())
                Flex::Shrink(FlexFactor::None)
            };
            let meta_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Color(lp.get_muted_foreground())
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Overflow(TextOverflow::Wrap)
            };
            let detail_card: NodeId = view! {
                column {
                    style: detail_card_style
                    row {
                        style: detail_hdr_style
                        view {
                            style: dot_style
                        }
                        text {
                            style: name_style
                            { node.get_label().clone() }
                        }
                        text {
                            style: meta_style
                            { header_meta }
                        }
                    }
                }
            };
            if !node.get_latest_target().trim().is_empty() {
                let target_style: Style = style! {
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number(11.0))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(lp.get_foreground())
                    Text::Overflow(TextOverflow::Wrap)
                    Flex::Shrink(FlexFactor::None)
                };
                let target_node: NodeId = view! {
                    text {
                        style: target_style
                        { node.get_latest_target().clone() }
                    }
                };
                ctx_f.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.append_child(detail_card, target_node);
                    },
                    (),
                );
            }
            if !node.get_latest_preview().trim().is_empty() {
                let preview_style: Style = style! {
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number(10.5))
                    Text::Color(lp.get_muted_foreground())
                    Text::Overflow(TextOverflow::Wrap)
                    Flex::Shrink(FlexFactor::None)
                };
                let preview_node: NodeId = view! {
                    text {
                        style: preview_style
                        { node.get_latest_preview().clone() }
                    }
                };
                ctx_f.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.append_child(detail_card, preview_node);
                    },
                    (),
                );
            }
            detail_card
        } else {
            let hint_text: String = if cur_graph.get_edges().is_empty() {
                t(cur_loc, I18N_KEY_CHAT_TOPOLOGY_EMPTY_HINT).to_string()
            } else {
                t(cur_loc, I18N_KEY_CHAT_TOPOLOGY_DETAIL_HINT).to_string()
            };
            let hint_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
                Flex::Shrink(FlexFactor::None)
            };
            view! {
                text {
                    style: hint_style
                    { hint_text }
                }
            }
        };
        vec![chip_row, detail_node]
    };
    let footer_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(6.0))
        Flex::Shrink(FlexFactor::None)
    };
    let footer_host: NodeId = view! {
        column {
            style: footer_host_style
            bind_children: build_inline_footer
        }
    };
    let panel_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(6.0))
        Flex::Shrink(FlexFactor::One)
        Layout::Overflow(Overflow::Hidden)
    };
    view! {
        column {
            style: panel_style
            { legend_row }
            { canvas_viewport }
            { footer_host }
        }
    }
}

/// Mounts the collapsible detail drawer for the selected Chat Inspector tab (`Skills`, `Mcp`, `Calls`, `Charter`, or `Topology`).
///
/// # Arguments
///
/// - `ChatInspectorTab` - Active inspector drawer tab.
/// - `&AgentClientState` - Shared reactive client state.
/// - `&[LoadedSkillSummary]` - Real discovered and active skill summaries.
/// - `&[LoadedMcpSummary]` - Real configured and plugin-bridged MCP server summaries.
/// - `&AgentCallTopologyGraph` - Live layered directed call topology graph snapshot.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted collapsible drawer container handle.
#[must_use]
fn mount_chat_inspector_drawer_inner(
    tab: ChatInspectorTab,
    state: &AgentClientState,
    skills: &[LoadedSkillSummary],
    mcps: &[LoadedMcpSummary],
    topology_graph: &AgentCallTopologyGraph,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let loc: AppLocale = state.active_locale_untracked();
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let drawer_title: &str = match tab {
        ChatInspectorTab::Skills => t(loc, I18N_KEY_INSPECTOR_TITLE_SKILLS),
        ChatInspectorTab::Mcp => t(loc, I18N_KEY_INSPECTOR_TITLE_MCP),
        ChatInspectorTab::Calls => t(loc, I18N_KEY_INSPECTOR_TITLE_CALLS),
        ChatInspectorTab::Charter => t(loc, I18N_KEY_CHAT_CHARTER_TITLE),
        ChatInspectorTab::Topology => t(loc, I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_TITLE),
        ChatInspectorTab::Snapshots => t(loc, I18N_KEY_CHAT_SNAPSHOTS_TITLE),
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let close_icon_style: Style = style! {
        Width::Size(Length::Number(13.0))
        Height::Size(Length::Number(13.0))
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_close = move |bounds: Rect, dl: &mut DisplayList| {
        let mapped: Color = UiThemeState::live_tokens_untracked(tokens)
            .get_palette()
            .get_muted_foreground();
        draw_exquisite_icon_by_key(ICON_KEY_CLOSE, bounds, dl, mapped);
    };
    let close_btn_style: Style = style! {
        Width::Size(Length::Number(30.0))
        Height::Size(Length::Number(30.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Background(COLOR_TRANSPARENT)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let st_close: AgentClientState = state.clone();
    let close_btn: NodeId = view! {
        row {
            style: close_btn_style
            role: A11yRole::Button
            a11y_label: t(loc, I18N_KEY_CHAT_A11Y_INSPECTOR_CLOSE).to_string()
            on_click: move |_: &Event| {
                st_close.close_chat_inspector();
            }
            canvas {
                style: close_icon_style
                painter: paint_close
            }
        }
    };
    let close_hover: PaintStyle = style! {
        Paint::Background(pal.get_muted())
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    let hdr_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let mut header_actions: Vec<NodeId> = Vec::new();
    let mut body_items: Vec<NodeId> = Vec::new();
    let empty_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Color(pal.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
        Space::Padding(Edges::new(4.0, 2.0, 4.0, 2.0))
    };
    match tab {
        ChatInspectorTab::Skills => {
            if skills.is_empty() {
                body_items.push(view! {
                    text {
                        style: empty_style
                        { t(loc, I18N_KEY_INSPECTOR_EMPTY_SKILLS) }
                    }
                });
            } else {
                for skill in skills.iter() {
                    let row_radius: f32 = geo.get_radius_sm();
                    let status_lbl: &str = if skill.get_active() {
                        t(loc, I18N_KEY_SKILLS_BADGE_ACTIVE)
                    } else {
                        t(loc, I18N_KEY_CHAT_SKILL_BADGE_TIER0)
                    };
                    let (badge_bg, badge_fg): (Color, Color) = if skill.get_active() {
                        let bg: Color = ThemeTokens::blend_over(
                            pal.get_success().with_alpha(30),
                            pal.get_card(),
                        );
                        let fg: Color = pal.readable_foreground_with(pal.get_foreground(), bg);
                        (bg, fg)
                    } else {
                        (pal.get_muted(), pal.get_muted_foreground())
                    };
                    let name_style: Style = style! {
                        Text::Size(Length::Number(12.5))
                        Text::Weight(FontWeight::SemiBold)
                        Text::Color(pal.get_foreground())
                        Flex::Shrink(FlexFactor::None)
                    };
                    let badge_style: Style = style! {
                        Width::Size(Length::FitContent)
                        Text::Size(Length::Number(10.0))
                        Text::Weight(FontWeight::Medium)
                        Text::Color(badge_fg)
                        Paint::Background(badge_bg)
                        Paint::Radius(Length::Number(RADIUS_PILL))
                        Space::Padding(Edges::new(2.0, 6.0, 2.0, 6.0))
                        Flex::Shrink(FlexFactor::None)
                    };
                    let src_style: Style = style! {
                        Width::Size(Length::FitContent)
                        Text::Size(Length::Number(10.0))
                        Text::Color(pal.get_muted_foreground())
                        Paint::Background(pal.get_muted())
                        Paint::Radius(Length::Number(RADIUS_PILL))
                        Space::Padding(Edges::new(2.0, 6.0, 2.0, 6.0))
                        Flex::Shrink(FlexFactor::None)
                    };
                    let desc_style: Style = style! {
                        Text::Size(Length::Number(11.5))
                        Text::Color(pal.get_muted_foreground())
                        Text::Overflow(TextOverflow::Wrap)
                    };
                    let top_left_style: Style = style! {
                        Flex::Grow(FlexFactor::One)
                        Flex::Shrink(FlexFactor::One)
                        Width::Min(Length::Number(0.0))
                        Flex::Direction(FlexDirection::Row)
                        Flex::Wrap(FlexWrap::Wrap)
                        Flex::AlignItems(AlignItems::Center)
                        Space::Gap(Length::Number(6.0))
                    };
                    let actions_row_style: Style = style! {
                        Flex::Direction(FlexDirection::Row)
                        Flex::AlignItems(AlignItems::Center)
                        Space::Gap(Length::Number(4.0))
                        Flex::Shrink(FlexFactor::None)
                    };
                    let top_row_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::Direction(FlexDirection::Row)
                        Flex::Wrap(FlexWrap::Wrap)
                        Flex::AlignItems(AlignItems::Center)
                        Flex::JustifyContent(JustifyContent::SpaceBetween)
                        Space::Gap(Length::Number(SPACE_XS))
                    };
                    let preview_path: String = skill.get_entry_path().clone();
                    let preview_title: String = skill.get_name().clone();
                    let st_prev: AgentClientState = state.clone();
                    let preview_lbl: &str = t(loc, I18N_KEY_INSPECTOR_BTN_PREVIEW);
                    let preview_btn: NodeId = mount_inspector_mini_chip(
                        None,
                        preview_lbl,
                        &format!("{preview_lbl} {}", skill.get_name()),
                        false,
                        tokens,
                        move |_: &Event| {
                            st_prev.open_local_file_preview(&preview_path, &preview_title);
                        },
                    );
                    let sid_act: String = skill.get_id().clone();
                    let is_act: bool = skill.get_active();
                    let st_act: AgentClientState = state.clone();
                    let action_lbl: &str = if is_act {
                        t(loc, I18N_KEY_INSPECTOR_BTN_UNLOAD)
                    } else {
                        t(loc, I18N_KEY_INSPECTOR_BTN_LOAD)
                    };
                    let action_btn: NodeId = mount_inspector_mini_chip(
                        None,
                        action_lbl,
                        &format!("{action_lbl} {}", skill.get_name()),
                        is_act,
                        tokens,
                        move |_: &Event| {
                            if is_act {
                                st_act.unload_progressive_skill(&sid_act);
                            } else {
                                st_act.load_progressive_skill(&sid_act);
                            }
                        },
                    );
                    let row_card_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::Direction(FlexDirection::Column)
                        Space::Gap(Length::Number(4.0))
                        Space::Padding(Edges::new(7.0, 10.0, 7.0, 10.0))
                        Paint::Background(pal.get_background())
                        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                        Paint::Radius(Length::Number(row_radius))
                        Flex::Shrink(FlexFactor::None)
                    };
                    let item_node: NodeId = view! {
                        column {
                            style: row_card_style
                            row {
                                style: top_row_style
                                row {
                                    style: top_left_style
                                    text {
                                        style: name_style
                                        { skill.get_name().clone() }
                                    }
                                    text {
                                        style: badge_style
                                        { status_lbl }
                                    }
                                    text {
                                        style: src_style
                                        { skill.get_source_label().clone() }
                                    }
                                }
                                row {
                                    style: actions_row_style
                                    { preview_btn }
                                    { action_btn }
                                }
                            }
                            text {
                                style: desc_style
                                { skill.get_description().clone() }
                            }
                        }
                    };
                    body_items.push(item_node);
                }
            }
        }
        ChatInspectorTab::Mcp => {
            if mcps.is_empty() {
                body_items.push(view! {
                    text {
                        style: empty_style
                        { t(loc, I18N_KEY_INSPECTOR_EMPTY_MCP) }
                    }
                });
            } else {
                for srv in mcps.iter() {
                    let row_radius: f32 = geo.get_radius_sm();
                    let dot_color: Color = if srv.get_enabled() {
                        pal.get_success()
                    } else {
                        pal.get_muted_foreground()
                    };
                    let dot_style: Style = style! {
                        Width::Size(Length::Number(7.0))
                        Height::Size(Length::Number(7.0))
                        Paint::Radius(Length::Number(RADIUS_PILL))
                        Paint::Background(dot_color)
                        Flex::Shrink(FlexFactor::None)
                    };
                    let name_style: Style = style! {
                        Text::Size(Length::Number(12.5))
                        Text::Weight(FontWeight::SemiBold)
                        Text::Color(pal.get_foreground())
                        Flex::Shrink(FlexFactor::None)
                    };
                    let tr_badge_style: Style = style! {
                        Width::Size(Length::FitContent)
                        Text::Family(FontFamily::Monospace)
                        Text::Size(Length::Number(10.0))
                        Text::Weight(FontWeight::Medium)
                        Text::Color(pal.get_foreground())
                        Paint::Background(pal.get_muted())
                        Paint::Radius(Length::Number(RADIUS_PILL))
                        Space::Padding(Edges::new(2.0, 6.0, 2.0, 6.0))
                        Flex::Shrink(FlexFactor::None)
                    };
                    let st_lbl: &str = if srv.get_enabled() {
                        t(loc, I18N_KEY_COMMON_ENABLED)
                    } else {
                        t(loc, I18N_KEY_SKILLS_BADGE_DISABLED)
                    };
                    let st_style: Style = style! {
                        Text::Size(Length::Number(10.5))
                        Text::Color(pal.get_muted_foreground())
                        Flex::Shrink(FlexFactor::None)
                    };
                    let top_row_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::Direction(FlexDirection::Row)
                        Flex::Wrap(FlexWrap::Wrap)
                        Flex::AlignItems(AlignItems::Center)
                        Space::Gap(Length::Number(6.0))
                    };
                    let ep_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Text::Family(FontFamily::Monospace)
                        Text::Size(Length::Number(11.0))
                        Text::Color(pal.get_muted_foreground())
                        Layout::Overflow(Overflow::Hidden)
                        Text::Overflow(TextOverflow::Ellipsis)
                    };
                    let card_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::Direction(FlexDirection::Column)
                        Space::Gap(Length::Number(5.0))
                        Space::Padding(Edges::new(7.0, 10.0, 7.0, 10.0))
                        Paint::Background(pal.get_background())
                        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                        Paint::Radius(Length::Number(row_radius))
                        Flex::Shrink(FlexFactor::None)
                    };
                    let endpoint_owned: String = srv.get_endpoint().clone();
                    let srv_card: NodeId = view! {
                        column {
                            style: card_style
                            row {
                                style: top_row_style
                                view {
                                    style: dot_style
                                }
                                text {
                                    style: name_style
                                    { srv.get_name().clone() }
                                }
                                text {
                                    style: tr_badge_style
                                    { srv.get_transport().clone() }
                                }
                                text {
                                    style: st_style
                                    { st_lbl }
                                }
                            }
                            if !endpoint_owned.is_empty() {
                                text {
                                    style: ep_style
                                    { endpoint_owned }
                                }
                            }
                        }
                    };
                    if !srv.get_exposed_tools().is_empty() {
                        let tools_row_style: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Flex::Direction(FlexDirection::Row)
                            Flex::Wrap(FlexWrap::Wrap)
                            Space::Gap(Length::Number(4.0))
                        };
                        let tools_row: NodeId = view! {
                            row {
                                style: tools_row_style
                            }
                        };
                        let mut tool_chips: Vec<NodeId> =
                            Vec::with_capacity(srv.get_exposed_tools().len());
                        for tname in srv.get_exposed_tools().iter() {
                            let chip_bg: Color = ThemeTokens::blend_over(
                                pal.get_primary().with_alpha(20),
                                pal.get_background(),
                            );
                            let chip_fg: Color =
                                pal.readable_foreground_with(pal.get_primary(), chip_bg);
                            let tchip_style: Style = style! {
                                Width::Size(Length::FitContent)
                                Text::Family(FontFamily::Monospace)
                                Text::Size(Length::Number(10.5))
                                Text::Color(chip_fg)
                                Paint::Background(chip_bg)
                                Paint::Radius(Length::Number(RADIUS_PILL))
                                Space::Padding(Edges::new(2.0, 7.0, 2.0, 7.0))
                                Flex::Shrink(FlexFactor::None)
                            };
                            tool_chips.push(view! {
                                text {
                                    style: tchip_style
                                    { tname.clone() }
                                }
                            });
                        }
                        let ctx_t: Context = Context::current();
                        ctx_t.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                for chip in tool_chips {
                                    tree.append_child(tools_row, chip);
                                }
                                tree.append_child(srv_card, tools_row);
                            },
                            (),
                        );
                    }
                    body_items.push(srv_card);
                }
            }
        }
        ChatInspectorTab::Calls => {}
        ChatInspectorTab::Charter => {
            let charter: TaskCharter = state.get_task_charter().get_untracked();
            let metrics: CoordinationMetrics = state.get_coordination_metrics().get_untracked();
            let bb: CoordinationBlackboardSnapshot =
                state.get_blackboard_snapshot().get_untracked();
            let saved_total: u64 = metrics.total_tokens_saved();
            let success_pct: u8 = metrics.tool_success_rate_pct();
            let cache_hit_pct: u8 = metrics.cache_hit_rate_pct();
            let cache_read_tok: u64 = metrics.get_cache_read_tokens();
            let total_prompt_tok: u64 = metrics.get_total_prompt_tokens();
            let (m_done, m_total): (usize, usize) = charter.milestone_progress();
            let pill_bg: Color = pal.get_muted();
            let pill_fg: Color = pal.get_foreground();
            let accent_bg: Color =
                ThemeTokens::blend_over(pal.get_primary().with_alpha(24), pal.get_background());
            let accent_fg: Color = pal.readable_foreground_with(pal.get_primary(), accent_bg);
            let ok_bg: Color =
                ThemeTokens::blend_over(pal.get_success().with_alpha(26), pal.get_background());
            let ok_fg: Color = pal.readable_foreground_with(pal.get_foreground(), ok_bg);
            let metrics_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(5.0))
                Flex::Shrink(FlexFactor::None)
            };
            let saved_total_text: String = AgentClientState::format_compact_tokens(saved_total);
            let schema_saved_text: String = metrics.get_schema_tokens_saved().to_string();
            let folded_saved_text: String = metrics.get_folded_tokens_saved().to_string();
            let compact_saved_text: String = metrics.get_compaction_tokens_saved().to_string();
            let saved_pill: NodeId = mount_chat_metric_chip(
                t_replace(
                    loc,
                    I18N_KEY_CHAT_CHARTER_SAVED_PILL,
                    &[
                        (I18N_PH_TOTAL, saved_total_text.as_str()),
                        (I18N_PH_SCHEMA, schema_saved_text.as_str()),
                        (I18N_PH_FOLDED, folded_saved_text.as_str()),
                        (I18N_PH_COMPACT, compact_saved_text.as_str()),
                    ],
                ),
                accent_bg,
                accent_fg,
            );
            let success_pct_text: String = success_pct.to_string();
            let calls_ok_text: String = metrics.get_tool_calls_succeeded().to_string();
            let calls_total_text: String = metrics.get_tool_calls_attempted().to_string();
            let rate_pill: NodeId = mount_chat_metric_chip(
                t_replace(
                    loc,
                    I18N_KEY_CHAT_CHARTER_TOOL_SUCCESS_PILL,
                    &[
                        (I18N_PH_PCT, success_pct_text.as_str()),
                        (I18N_PH_OK, calls_ok_text.as_str()),
                        (I18N_PH_TOTAL, calls_total_text.as_str()),
                    ],
                ),
                ok_bg,
                ok_fg,
            );
            let cache_pill_text: String = if total_prompt_tok > 0 {
                let cache_pct_text: String = cache_hit_pct.to_string();
                let cache_read_text: String =
                    AgentClientState::format_compact_tokens(cache_read_tok);
                let prompt_total_text: String =
                    AgentClientState::format_compact_tokens(total_prompt_tok);
                t_replace(
                    loc,
                    I18N_KEY_CHAT_CHARTER_CACHE_HIT_PILL,
                    &[
                        (I18N_PH_PCT, cache_pct_text.as_str()),
                        (I18N_PH_READ, cache_read_text.as_str()),
                        (I18N_PH_TOTAL, prompt_total_text.as_str()),
                    ],
                )
            } else {
                t(loc, I18N_KEY_CHAT_CHARTER_CACHE_HIT_EMPTY).to_string()
            };
            let cache_pill: NodeId = mount_chat_metric_chip(cache_pill_text, ok_bg, ok_fg);
            let active_tools_text: String = metrics.get_active_tool_count().to_string();
            let total_tools_text: String = metrics.get_total_tool_count().to_string();
            let repaired_text: String = metrics.get_tool_calls_repaired().to_string();
            let loops_text: String = metrics.get_doom_loops_prevented().to_string();
            let tools_pill: NodeId = mount_chat_metric_chip(
                t_replace(
                    loc,
                    I18N_KEY_CHAT_CHARTER_TOOLS_PILL,
                    &[
                        (I18N_PH_ACTIVE, active_tools_text.as_str()),
                        (I18N_PH_TOTAL, total_tools_text.as_str()),
                        (I18N_PH_REPAIRED, repaired_text.as_str()),
                        (I18N_PH_LOOPS, loops_text.as_str()),
                    ],
                ),
                pill_bg,
                pill_fg,
            );
            let compact_threshold_pct: u8 = state
                .effective_compaction_window_budget()
                .get_soft_threshold_pct();
            let tier_label: String = I18nLabels::budget_tier_for_threshold(
                loc,
                metrics.get_budget_tier(),
                compact_threshold_pct,
            );
            let compaction_count_text: String = charter.get_compaction_count().to_string();
            let budget_pill: NodeId = mount_chat_metric_chip(
                t_replace(
                    loc,
                    I18N_KEY_CHAT_CHARTER_BUDGET_PILL,
                    &[
                        (I18N_PH_TIER, tier_label.as_str()),
                        (I18N_PH_COUNT, compaction_count_text.as_str()),
                    ],
                ),
                pill_bg,
                pill_fg,
            );
            body_items.push(view! {
                row {
                    style: metrics_row_style
                    { saved_pill }
                    { cache_pill }
                    { rate_pill }
                    { tools_pill }
                    { budget_pill }
                }
            });
            if !charter.has_active_content()
                && bb.get_leases().is_empty()
                && bb.get_facts().is_empty()
            {
                body_items.push(view! {
                    text {
                        style: empty_style
                        { t(loc, I18N_KEY_CHAT_CHARTER_EMPTY_HINT) }
                    }
                });
            } else {
                if !charter.get_goal().trim().is_empty() {
                    body_items.push(mount_charter_section_card(
                        t(loc, I18N_KEY_CHAT_CHARTER_SEC_GOAL).to_string(),
                        charter.get_goal().clone(),
                        pal,
                        geo,
                    ));
                }
                if !charter.get_current_focus().trim().is_empty() {
                    body_items.push(mount_charter_section_card(
                        t(loc, I18N_KEY_CHAT_CHARTER_SEC_FOCUS).to_string(),
                        charter.get_current_focus().clone(),
                        pal,
                        geo,
                    ));
                }
                if !charter.get_milestones().is_empty() {
                    let m_done_text: String = m_done.to_string();
                    let m_total_text: String = m_total.to_string();
                    let ms_heading: String = t_replace(
                        loc,
                        I18N_KEY_CHAT_CHARTER_MILESTONES,
                        &[
                            (I18N_PH_DONE, m_done_text.as_str()),
                            (I18N_PH_TOTAL, m_total_text.as_str()),
                        ],
                    );
                    let ms_lines: String = charter
                        .get_milestones()
                        .iter()
                        .map(|item: &CharterMilestone| {
                            if item.get_evidence().is_empty() {
                                format!(
                                    "{} {} — {}",
                                    item.get_status().checkbox_marker(),
                                    item.get_id(),
                                    item.get_title()
                                )
                            } else {
                                format!(
                                    "{} {} — {} ({})",
                                    item.get_status().checkbox_marker(),
                                    item.get_id(),
                                    item.get_title(),
                                    item.get_evidence()
                                )
                            }
                        })
                        .collect::<Vec<String>>()
                        .join("\n");
                    body_items.push(mount_charter_section_card(ms_heading, ms_lines, pal, geo));
                }
                if !charter.get_hard_constraints().is_empty() {
                    let c_lines: String = charter
                        .get_hard_constraints()
                        .iter()
                        .map(|c: &String| format!("• {c}"))
                        .collect::<Vec<String>>()
                        .join("\n");
                    body_items.push(mount_charter_section_card(
                        t(loc, I18N_KEY_CHAT_CHARTER_SEC_CONSTRAINTS).to_string(),
                        c_lines,
                        pal,
                        geo,
                    ));
                }
                if !charter.get_decisions_made().is_empty() {
                    let d_lines: String = charter
                        .get_decisions_made()
                        .iter()
                        .map(|d: &String| format!("• {d}"))
                        .collect::<Vec<String>>()
                        .join("\n");
                    body_items.push(mount_charter_section_card(
                        t(loc, I18N_KEY_CHAT_CHARTER_SEC_DECISIONS).to_string(),
                        d_lines,
                        pal,
                        geo,
                    ));
                }
                if !bb.get_leases().is_empty()
                    || !bb.get_facts().is_empty()
                    || !charter.get_verified_facts().is_empty()
                {
                    let mut bb_lines: Vec<String> = Vec::new();
                    for lease in bb.get_leases().iter() {
                        let mode_lbl: &str = if lease.get_exclusive() {
                            t(loc, I18N_KEY_CHAT_LEASE_RW)
                        } else {
                            t(loc, I18N_KEY_CHAT_LEASE_RO)
                        };
                        bb_lines.push(t_replace(
                            loc,
                            I18N_KEY_CHAT_CHARTER_LEASE,
                            &[
                                (I18N_PH_MODE, mode_lbl),
                                (I18N_PH_PATH, lease.get_path_prefix().as_str()),
                                (I18N_PH_OWNER, lease.get_owner_agent().as_str()),
                            ],
                        ));
                    }
                    for fact in bb.get_facts().iter() {
                        bb_lines.push(t_replace(
                            loc,
                            I18N_KEY_CHAT_CHARTER_FACT,
                            &[
                                (I18N_PH_KEY, fact.get_key().as_str()),
                                (I18N_PH_VALUE, fact.get_value().as_str()),
                                (I18N_PH_SOURCE, fact.get_source_agent().as_str()),
                            ],
                        ));
                    }
                    for fact in charter.get_verified_facts().iter() {
                        if !bb
                            .get_facts()
                            .iter()
                            .any(|existing: &BlackboardFact| existing.get_key() == fact.get_key())
                        {
                            bb_lines.push(t_replace(
                                loc,
                                I18N_KEY_CHAT_CHARTER_FACT,
                                &[
                                    (I18N_PH_KEY, fact.get_key().as_str()),
                                    (I18N_PH_VALUE, fact.get_value().as_str()),
                                    (I18N_PH_SOURCE, fact.get_source_agent().as_str()),
                                ],
                            ));
                        }
                    }
                    body_items.push(mount_charter_section_card(
                        t(loc, I18N_KEY_CHAT_CHARTER_SEC_BLACKBOARD).to_string(),
                        bb_lines.join("\n"),
                        pal,
                        geo,
                    ));
                }
            }
        }
        ChatInspectorTab::Topology => {
            body_items.push(view! {
                AgentCallTopologyPanel {
                    graph: topology_graph.clone()
                    state: state.clone()
                    is_compact: is_compact
                    tokens: tokens
                }
            });
        }
        ChatInspectorTab::Snapshots => {
            let st_save: AgentClientState = state.clone();
            let save_btn: NodeId = view! {
                EuvButton {
                    label: t(loc, I18N_KEY_CHAT_SNAPSHOTS_SAVE).to_string()
                    tokens: tokens
                    small()
                    on_click: move |_: &Event| {
                        let _: Option<SessionSnapshotSummary> = st_save
                        .capture_active_session_snapshot("", SessionSnapshotTrigger::Manual);
                    }
                }
            };
            header_actions.push(save_btn);
            let snaps: Vec<SessionSnapshotSummary> =
                state.get_active_thread_snapshots().get_untracked();
            if snaps.is_empty() {
                body_items.push(view! {
                    text {
                        style: empty_style
                        { t(loc, I18N_KEY_CHAT_SNAPSHOTS_EMPTY) }
                    }
                });
            } else {
                for snap in snaps.into_iter() {
                    let snap_id: String = snap.get_id().clone();
                    let snap_label: &str = snap.get_label().trim();
                    let raw_trigger_label: &str = snap.get_trigger().display_label().trim();
                    let trigger_label: &str =
                        I18nLabels::snapshot_trigger(loc, snap.get_trigger()).trim();
                    let matches_raw_trigger: bool = !snap_label.is_empty()
                        && snap_label.eq_ignore_ascii_case(raw_trigger_label);
                    let matches_loc_trigger: bool =
                        !snap_label.is_empty() && snap_label.eq_ignore_ascii_case(trigger_label);
                    let title_label: String = if matches_raw_trigger {
                        trigger_label.to_string()
                    } else {
                        snap.get_label().clone()
                    };
                    let is_dup_trigger: bool = matches_raw_trigger || matches_loc_trigger;
                    let meta_line: String = if trigger_label.is_empty() || is_dup_trigger {
                        format!("{} · {}", snap.get_message_count(), snap.get_created_at())
                    } else {
                        format!(
                            "{trigger_label} · {} · {}",
                            snap.get_message_count(),
                            snap.get_created_at()
                        )
                    };
                    let st_res: AgentClientState = state.clone();
                    let res_id: String = snap_id.clone();
                    let restore_btn: NodeId = view! {
                        EuvButton {
                            label: t(loc, I18N_KEY_CHAT_SNAPSHOTS_RESTORE).to_string()
                            tokens: tokens
                            secondary()
                            small()
                            on_click: move |_: &Event| {
                                let _: Result<SessionSnapshotSummary, String> =
                                st_res.rollback_active_session_to_snapshot(&res_id);
                            }
                        }
                    };
                    let st_del: AgentClientState = state.clone();
                    let del_id: String = snap_id;
                    let delete_btn: NodeId = view! {
                        EuvButton {
                            label: t(loc, I18N_KEY_CHAT_SNAPSHOTS_DELETE).to_string()
                            tokens: tokens
                            ghost()
                            small()
                            on_click: move |_: &Event| {
                                let _: Result<SessionSnapshotSummary, String> =
                                st_del.delete_active_session_snapshot(&del_id);
                            }
                        }
                    };
                    let row_card_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::Direction(FlexDirection::Row)
                        Flex::AlignItems(AlignItems::Center)
                        Flex::JustifyContent(JustifyContent::SpaceBetween)
                        Space::Gap(Length::Number(SPACE_XS))
                        Space::Padding(Edges::all(SPACE_XS))
                        Paint::Background(pal.get_muted())
                        Paint::Radius(Length::Number(geo.get_radius_sm()))
                        Flex::Shrink(FlexFactor::None)
                    };
                    let info_col_style: Style = style! {
                        Flex::Grow(FlexFactor::One)
                        Flex::Shrink(FlexFactor::One)
                        Width::Min(Length::Number(0.0))
                        Flex::Direction(FlexDirection::Column)
                        Space::Gap(Length::Number(2.0))
                    };
                    let lbl_style: Style = style! {
                        Text::Size(Length::Number(12.0))
                        Text::Weight(FontWeight::Medium)
                        Text::Color(pal.get_foreground())
                        Text::Overflow(TextOverflow::Ellipsis)
                    };
                    let meta_style: Style = style! {
                        Text::Size(Length::Number(10.5))
                        Text::Color(pal.get_muted_foreground())
                        Text::Overflow(TextOverflow::Ellipsis)
                    };
                    let btns_style: Style = style! {
                        Flex::Direction(FlexDirection::Row)
                        Flex::AlignItems(AlignItems::Center)
                        Space::Gap(Length::Number(4.0))
                        Flex::Shrink(FlexFactor::None)
                    };
                    body_items.push(view! {
                        row {
                            style: row_card_style
                            column {
                                style: info_col_style
                                text {
                                    style: lbl_style
                                    { title_label }
                                }
                                text {
                                    style: meta_style
                                    { meta_line }
                                }
                            }
                            row {
                                style: btns_style
                                { restore_btn }
                                { delete_btn }
                            }
                        }
                    });
                }
            }
        }
    }
    let mut calls_pinned_controls: Vec<NodeId> = Vec::new();
    let mut calls_dynamic_body: Option<NodeId> = None;
    let mut calls_scope_opt: Option<Scope> = None;
    if tab == ChatInspectorTab::Calls {
        let search_sig: Signal<String> = Signal::new(String::new());
        let init_trace_filter: ChatTraceFilter = state.get_chat_trace_filter().get_untracked();
        let init_filter_idx: usize = match init_trace_filter {
            ChatTraceFilter::All => 0,
            ChatTraceFilter::Tools => 1,
            ChatTraceFilter::Mcp => 2,
            ChatTraceFilter::Skills => 3,
        };
        let filter_idx_sig: Signal<usize> = Signal::new(init_filter_idx);
        let view_idx_sig: Signal<usize> = Signal::new(0);
        let filter_options: Vec<String> = vec![
            t(loc, I18N_KEY_INSPECTOR_FILTER_ALL).to_string(),
            t(loc, I18N_KEY_INSPECTOR_FILTER_TOOLS).to_string(),
            t(loc, I18N_KEY_INSPECTOR_FILTER_MCP).to_string(),
            t(loc, I18N_KEY_INSPECTOR_FILTER_SKILLS).to_string(),
            t(loc, I18N_KEY_INSPECTOR_FILTER_ERRORS).to_string(),
        ];
        let view_options: Vec<String> = vec![
            t(loc, I18N_KEY_INSPECTOR_VIEW_LIST).to_string(),
            t(loc, I18N_KEY_INSPECTOR_VIEW_WATERFALL).to_string(),
        ];
        let search_bar: NodeId = view! {
            EuvSearchBar {
                value: search_sig
                placeholder: t(loc, I18N_KEY_INSPECTOR_SEARCH_CALLS).to_string()
                tokens: tokens
            }
        };
        let filter_seg: NodeId = view! {
            EuvSegmented {
                options: filter_options
                selected: filter_idx_sig
                tokens: tokens
            }
        };
        let view_seg: NodeId = view! {
            EuvSegmented {
                options: view_options
                selected: view_idx_sig
                tokens: tokens
            }
        };
        let st_exp_hdr: AgentClientState = state.clone();
        let exp_hdr_lbl: &str = t(loc, I18N_KEY_CHAT_CALL_EXPAND_ALL);
        let exp_hdr_btn: NodeId = view! {
            EuvButton {
                label: exp_hdr_lbl.to_string()
                tokens: tokens
                outline()
                small()
                on_click: move |_: &Event| {
                    let merged: Vec<AgentCallRecord> = merge_live_and_persisted_calls(&st_exp_hdr);
                    let visible_ids: Vec<String> = merged
                        .iter()
                        .map(|r: &AgentCallRecord| r.get_id().clone())
                        .collect();
                    if visible_ids.is_empty() {
                        return;
                    }
                    let all_open: bool = st_exp_hdr
                        .get_expanded_call_ids()
                        .try_with_ref_untracked(|set: &BTreeSet<String>| {
                            visible_ids
                                .iter()
                                .all(|cid: &String| set.contains(cid.as_str()))
                        })
                        .unwrap_or(false);
                    st_exp_hdr.set_call_records_expanded_batch(&visible_ids, !all_open);
                }
            }
        };
        header_actions.push(exp_hdr_btn);
        calls_pinned_controls.push(search_bar);
        calls_pinned_controls.push(filter_seg);
        calls_pinned_controls.push(view_seg);
        let st_sync_filter: AgentClientState = state.clone();
        let trace_filter_sig: Signal<ChatTraceFilter> = state.get_chat_trace_filter();
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let ext: ChatTraceFilter = trace_filter_sig.get();
                let mapped: usize = match ext {
                    ChatTraceFilter::All => 0,
                    ChatTraceFilter::Tools => 1,
                    ChatTraceFilter::Mcp => 2,
                    ChatTraceFilter::Skills => 3,
                };
                if filter_idx_sig.get_untracked() != 4 {
                    let _: bool = filter_idx_sig.set_if_changed(mapped);
                }
            });
            Effect::new(move || {
                let next_idx: usize = filter_idx_sig.get();
                let maybe_trace: Option<ChatTraceFilter> = match next_idx {
                    0 => Some(ChatTraceFilter::All),
                    1 => Some(ChatTraceFilter::Tools),
                    2 => Some(ChatTraceFilter::Mcp),
                    3 => Some(ChatTraceFilter::Skills),
                    _ => None,
                };
                if let Some(tf) = maybe_trace
                    && st_sync_filter.get_chat_trace_filter().get_untracked() != tf
                {
                    st_sync_filter.select_chat_trace_filter(tf);
                }
            })
        });
        calls_scope_opt = Some(sync_scope);
        let st_calls_body: AgentClientState = state.clone();
        let persisted_sig: Signal<Vec<AgentCallRecord>> = state.get_thread_call_records();
        let streaming_sig: Signal<Vec<AgentCallRecord>> = state.get_streaming_call_records();
        let build_calls_body = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let lp: ThemePalette = live_tok.get_palette();
            let b_loc: AppLocale = st_calls_body.active_locale_untracked();
            persisted_sig.track();
            streaming_sig.track();
            let cur_filter: ChatCallsInspectorFilter = match filter_idx_sig.get() {
                1 => ChatCallsInspectorFilter::Tools,
                2 => ChatCallsInspectorFilter::Mcp,
                3 => ChatCallsInspectorFilter::Skills,
                4 => ChatCallsInspectorFilter::Errors,
                _ => ChatCallsInspectorFilter::All,
            };
            let is_waterfall: bool = view_idx_sig.get() == 1;
            let q_lower: String = search_sig.get().trim().to_ascii_lowercase();
            let merged: Vec<AgentCallRecord> = merge_live_and_persisted_calls(&st_calls_body);
            let filtered: Vec<AgentCallRecord> = merged
                .into_iter()
                .filter(|rec: &AgentCallRecord| {
                    let cat_ok: bool = match cur_filter {
                        ChatCallsInspectorFilter::All => true,
                        ChatCallsInspectorFilter::Tools => matches!(
                            rec.get_category(),
                            AgentCallCategory::ToolCall | AgentCallCategory::ClientControl
                        ),
                        ChatCallsInspectorFilter::Mcp => {
                            rec.get_category() == AgentCallCategory::McpCall
                        }
                        ChatCallsInspectorFilter::Skills => {
                            rec.get_category() == AgentCallCategory::SkillLoad
                        }
                        ChatCallsInspectorFilter::Errors => matches!(
                            rec.get_status(),
                            AgentCallStatus::Failed | AgentCallStatus::Cancelled
                        ),
                    };
                    if !cat_ok {
                        return false;
                    }
                    if q_lower.is_empty() {
                        return true;
                    }
                    rec.get_name().to_ascii_lowercase().contains(&q_lower)
                        || rec
                            .get_source_label()
                            .to_ascii_lowercase()
                            .contains(&q_lower)
                        || rec
                            .get_arguments_json()
                            .to_ascii_lowercase()
                            .contains(&q_lower)
                        || rec
                            .get_output_text()
                            .to_ascii_lowercase()
                            .contains(&q_lower)
                })
                .collect();
            if filtered.is_empty() {
                let b_empty_style: Style = style! {
                    Text::Size(Length::Number(12.0))
                    Text::Color(lp.get_muted_foreground())
                    Text::Overflow(TextOverflow::Wrap)
                    Space::Padding(Edges::new(4.0, 2.0, 4.0, 2.0))
                };
                return vec![view! {
                    text {
                        style: b_empty_style
                        { t(b_loc, I18N_KEY_INSPECTOR_EMPTY_CALLS) }
                    }
                }];
            }
            if is_waterfall {
                let total_ms: f32 = filtered
                    .iter()
                    .map(|r: &AgentCallRecord| r.get_duration_ms().max(1) as f32)
                    .sum::<f32>()
                    .max(1.0);
                let mut offset_acc: f32 = 0.0;
                let mut spans: Vec<EuvTraceSpan> = Vec::with_capacity(filtered.len());
                for rec in filtered.iter() {
                    let dur_f: f32 = rec.get_duration_ms().max(1) as f32;
                    let off_frac: f32 = (offset_acc / total_ms).clamp(0.0, 0.95);
                    let w_frac: f32 = (dur_f / total_ms).clamp(0.05, 1.0 - off_frac);
                    offset_acc += dur_f;
                    let (verb, detail): (String, String) =
                        split_call_verb_and_detail_localized(rec, b_loc);
                    let span_label: String = if detail.is_empty() {
                        verb
                    } else {
                        format!("{verb}{CHAT_CALL_TARGET_SEP}{detail}")
                    };
                    spans.push(EuvTraceSpan::new(
                        span_label,
                        rec.get_duration_ms() as f32,
                        off_frac,
                        w_frac,
                        call_status_to_tone(rec.get_status()),
                    ));
                }
                return vec![view! {
                    EuvTrace {
                        title: t(b_loc, I18N_KEY_INSPECTOR_WATERFALL_TITLE).to_string()
                        spans: spans
                        tokens: live_tok
                    }
                }];
            }
            let mut cards: Vec<NodeId> = Vec::with_capacity(filtered.len());
            for rec in filtered.iter().rev() {
                cards.push(mount_call_record_card(rec, &st_calls_body, live_tok));
            }
            cards
        };
        let calls_body_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(6.0))
            Flex::Shrink(FlexFactor::None)
        };
        calls_dynamic_body = Some(view! {
            column {
                style: calls_body_style
                bind_children: build_calls_body
            }
        });
    }
    let scroll_inner_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(6.0))
        Flex::Shrink(FlexFactor::None)
    };
    let scroll_inner: NodeId = view! {
        column {
            style: scroll_inner_style
        }
    };
    let vp_h_now: f32 = Context::current()
        .get_viewport_size()
        .get_untracked()
        .get_height()
        .max(480.0);
    let popover_budget_h: f32 = AgentSafeSync::clamp_f32(vp_h_now * 0.52, 180.0, 460.0) - 8.0;
    let chrome_reserve_h: f32 = if tab == ChatInspectorTab::Calls {
        178.0
    } else {
        66.0
    };
    let base_body_px: f32 = if tab == ChatInspectorTab::Topology {
        if is_compact { 268.0 } else { 336.0 }
    } else if is_compact {
        CHAT_INSPECTOR_MAX_BODY_COMPACT_PX
    } else {
        CHAT_INSPECTOR_MAX_BODY_PX
    };
    let max_body_px: f32 = base_body_px.min((popover_budget_h - chrome_reserve_h).max(110.0));
    let drawer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Height::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::all(10.0))
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Flex::Shrink(FlexFactor::One)
        Layout::Overflow(Overflow::Hidden)
    };
    let hdr_actions_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let mut hdr_actions_row: NodeId = NodeId::default();
    let drawer_node: NodeId = view! {
        column {
            style: drawer_style
            role: A11yRole::Group
            a11y_label: t(loc, I18N_KEY_CHAT_A11Y_INSPECTOR_DRAWER).to_string()
            row {
                style: hdr_row_style
                text {
                    style: title_style
                    { drawer_title }
                }
                row {
                    node_ref: hdr_actions_row
                    style: hdr_actions_style
                }
            }
        }
    };
    let scroll_pad_r: f32 = if tab == ChatInspectorTab::Topology {
        0.0
    } else {
        DESKTOP_SCROLLBAR_GUTTER_PX
    };
    let scroll_box_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Height::Max(Length::Number(max_body_px))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::One)
        Space::Padding(Edges::new(0.0, scroll_pad_r, 0.0, 0.0))
        Layout::Overflow(Overflow::Scroll)
    };
    let scroll_node: NodeId = view! {
        scroll {
            style: scroll_box_style
            { scroll_inner }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(close_btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(close_hover));
            }
            for action_node in header_actions {
                tree.append_child(hdr_actions_row, action_node);
            }
            tree.append_child(hdr_actions_row, close_btn);
            for ctrl in calls_pinned_controls {
                tree.append_child(drawer_node, ctrl);
            }
            if let Some(dyn_body) = calls_dynamic_body {
                tree.append_child(scroll_inner, dyn_body);
            } else {
                for item in body_items {
                    tree.append_child(scroll_inner, item);
                }
            }
            if let Some(calls_scope) = calls_scope_opt {
                tree.attach_scope(drawer_node, calls_scope);
            }
            tree.append_child(drawer_node, scroll_node);
        },
        (),
    );
    drawer_node
}

/// Merges persisted `thread_call_records` and live `streaming_call_records` in chronological order, deduplicating by record ID with live records taking precedence.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `Vec<AgentCallRecord>` - Deduplicated chronological execution records for the active thread.
#[must_use]
fn merge_live_and_persisted_calls(state: &AgentClientState) -> Vec<AgentCallRecord> {
    let persisted: Vec<AgentCallRecord> = state.get_thread_call_records().get_untracked();
    let live: Vec<AgentCallRecord> = state.get_streaming_call_records().get_untracked();
    let mut merged: Vec<AgentCallRecord> = Vec::with_capacity(persisted.len() + live.len());
    let mut id_to_idx: HashMap<String, usize> =
        HashMap::with_capacity(persisted.len() + live.len());
    for rec in persisted.into_iter() {
        let cid: String = rec.get_id().clone();
        if let Some(&pos) = id_to_idx.get(&cid) {
            merged[pos] = rec;
        } else {
            let _: Option<usize> = id_to_idx.insert(cid, merged.len());
            merged.push(rec);
        }
    }
    for rec in live.into_iter() {
        let cid: String = rec.get_id().clone();
        if let Some(&pos) = id_to_idx.get(&cid) {
            merged[pos] = rec;
        } else {
            let _: Option<usize> = id_to_idx.insert(cid, merged.len());
            merged.push(rec);
        }
    }
    merged
}

/// Mounts a sleek compact `28px` `RADIUS_PILL` indicator badge in the Chat inspector strip showing that messages and tool executions for the active thread are running remotely on a paired PC.
///
/// # Arguments
///
/// - `&str` - Display name of the paired remote PC.
/// - `f32` - Horizontal inner padding matching neighboring inspector chips.
/// - `ThemeTokens` - Active live design tokens.
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `NodeId` - Mounted `Remote PC: <pc_name>` badge pill node handle.
#[must_use]
fn mount_remote_pc_strip_badge(
    pc_name: &str,
    pad_x: f32,
    tokens: ThemeTokens,
    state: &AgentClientState,
) -> NodeId {
    let lp: ThemePalette = tokens.get_palette();
    let lg: ThemeGeometry = tokens.get_geometry();
    let pri_col: Color = lp.get_primary();
    let pill_bg: Color = ThemeTokens::blend_over(
        pri_col.with_alpha(CHAT_REMOTE_PC_PILL_BG_ALPHA),
        lp.get_background(),
    );
    let hover_bg: Color = ThemeTokens::blend_over(
        pri_col.with_alpha(CHAT_REMOTE_PC_PILL_HOVER_ALPHA),
        lp.get_background(),
    );
    let pill_fg: Color = lp.readable_foreground_with(pri_col, pill_bg);
    let border_w: f32 = lg.get_border_width();
    let icon_style: Style = style! {
        Width::Size(Length::Number(CHAT_TOOLBAR_CHIP_ICON_PX))
        Height::Size(Length::Number(CHAT_TOOLBAR_CHIP_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_pc = move |bounds: Rect, dl: &mut DisplayList| {
        draw_remote_pc_monitor_icon(bounds, dl, pill_fg);
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(CHAT_TOOLBAR_CHIP_FONT_PX))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pill_fg)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let pill_style: Style = style! {
        Width::Size(Length::FitContent)
        Width::Max(Length::Number(CHAT_REMOTE_PC_PILL_MAX_W_PX))
        Height::Size(Length::Number(CHAT_TOOLBAR_CHIP_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(CHAT_TOOLBAR_CHIP_GAP_PX))
        Space::Padding(Edges::new(0.0, pad_x, 0.0, pad_x))
        Paint::Background(pill_bg)
        Paint::Border(Border::new(border_w, pri_col))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(border_w, pri_col))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    let badge_loc: AppLocale = state.active_locale_untracked();
    let badge_text: String = format!("{}{pc_name}", t(badge_loc, I18N_KEY_CHAT_REMOTE_PC_PREFIX));
    let badge_a11y: String = t_replace(
        badge_loc,
        I18N_KEY_CHAT_A11Y_REMOTE_PC_TARGET,
        &[(I18N_PH_NAME, pc_name)],
    );
    let st_open: AgentClientState = state.clone();
    let on_open_settings = move |_: &Event| {
        st_open.select_plugin_view(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS);
    };
    let pill_node: NodeId = view! {
        row {
            style: pill_style
            role: A11yRole::Button
            a11y_label: badge_a11y
            on_click: on_open_settings
            canvas {
                style: icon_style
                painter: paint_pc
            }
            text {
                style: lbl_style
                { badge_text }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(pill_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    pill_node
}

/// Mounts the unified Center Chat stage with Editorial Welcome Stage, Quick-Connect Model Card, live `UserPreferences` lane/density/telemetry wiring, dynamic plugin `/` autocomplete, inline per-message `DynamicUiBlock`s, live SSE streaming Markdown, and wired message copy actions.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` on compact mobile screens.
/// - `f32` - Active viewport logical height in pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted chat stage column handle.
#[cfg(test)]
#[must_use]
pub(crate) fn mount_chat_panel(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
    vp_height: f32,
) -> NodeId {
    view! {
        ChatPanel {
            state: state.clone()
            tokens: tokens
            is_compact: is_compact
            vp_height: vp_height
        }
    }
}

/// Copies a chat code or message snippet to the clipboard and records a copy audit log entry.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&str` - Raw snippet text to copy.
/// - `&str` - Log message recording the copy action.
fn handle_chat_copy_snippet(state: &AgentClientState, raw: &str, log_msg: &str) {
    let _: bool = Context::current().copy_to_clipboard(raw);
    state.push_log(LogLevel::Info, CHAT_LOG_SRC_COPY, log_msg.to_string());
}

/// Mounts the centered "Load earlier messages" pill button prepended to windowed long chat threads.
///
/// # Arguments
///
/// - `usize` - Number of older historical messages currently hidden above the active render window.
/// - `bool` - `true` on compact mobile viewports for `>= 44px` touch target sizing.
/// - `Signal<usize>` - Reactive visible window size incremented when clicked.
/// - `AppLocale` - Active UI locale for the button caption.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted load-earlier button wrapper row handle.
#[must_use]
fn mount_load_earlier_messages_btn(
    hidden_count: usize,
    is_compact: bool,
    visible_window_sig: Signal<usize>,
    locale: AppLocale,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (bg, fg, border, hov): (Color, Color, Color, Color) =
        resolve_composer_chip_colors(ComposerChipTone::Neutral, pal);
    let btn_h: f32 = if is_compact {
        CHAT_TOOLBAR_TOUCH_TARGET_MOBILE_PX
    } else {
        32.0
    };
    let btn_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(btn_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(0.0, 14.0, 0.0, 14.0))
        Paint::Background(bg)
        Paint::Border(Border::new(geo.get_border_width(), border))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg)
        Text::Overflow(TextOverflow::Clip)
        Interact::PointerEvents(PointerEvents::None)
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::new(4.0, 0.0, 4.0, 0.0))
        Flex::Shrink(FlexFactor::None)
    };
    let label_text: String = format!("{} ({hidden_count})", t(locale, I18N_KEY_CHAT_LOAD_EARLIER));
    let mut btn_node: NodeId = NodeId::default();
    let wrap: NodeId = view! {
        row {
            style: row_style
            row {
                node_ref: btn_node
                style: btn_style
                role: A11yRole::Button
                a11y_label: t(locale, I18N_KEY_CHAT_A11Y_LOAD_EARLIER).to_string()
                on_click: move |_: &Event| {
                    let next_win: usize = visible_window_sig
                    .get_untracked()
                    .saturating_add(CHAT_MESSAGE_WINDOW_STEP);
                    let _: bool = visible_window_sig.set_if_changed(next_win);
                }
                text {
                    style: lbl_style
                    { label_text }
                }
            }
        }
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hov)
        Paint::Border(Border::new(geo.get_border_width(), border))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    attach_chat_hover_paint(btn_node, hover_paint);
    wrap
}

/// Mounts a single interactive menu row inside the `+` composer popover with theme-tokenized active/hover states.
///
/// # Arguments
///
/// - `&'static str` - Vector icon lookup key.
/// - `String` - Visible action label.
/// - `String` - Accessible button label.
/// - `bool` - `true` when this media source is currently active.
/// - `f32` - Row height in logical pixels.
/// - `ThemeTokens` - Active live design tokens.
/// - `Rc<dyn Fn()>` - Click callback executed on activation.
///
/// # Returns
///
/// - `NodeId` - Mounted popover menu row handle.
#[must_use]
fn mount_composer_plus_menu_row(
    icon_key: &'static str,
    label: String,
    a11y: String,
    is_active: bool,
    row_h: f32,
    tokens: ThemeTokens,
    on_click: Rc<dyn Fn()>,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let tone: ComposerChipTone = if is_active {
        ComposerChipTone::PrimaryActive
    } else {
        ComposerChipTone::Neutral
    };
    let (row_bg, row_fg, _, row_hov): (Color, Color, Color, Color) =
        resolve_composer_chip_colors(tone, pal);
    let ic_style: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_ic = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let (_, fg, _, _): (Color, Color, Color, Color) = resolve_composer_chip_colors(tone, lp);
        draw_exquisite_icon_by_key(icon_key, bounds, dl, fg);
    };
    let txt_st: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(row_fg)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Interact::PointerEvents(PointerEvents::None)
    };
    let r_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(row_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(10.0))
        Space::Padding(Edges::new(0.0, 12.0, 0.0, 12.0))
        Paint::Background(if is_active { row_bg } else { COLOR_TRANSPARENT })
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let item_node: NodeId = view! {
        row {
            style: r_style
            role: A11yRole::Button
            a11y_label: a11y
            on_click: move |_: &Event| {
                on_click();
            }
            canvas {
                style: ic_style
                painter: paint_ic
            }
            text {
                style: txt_st
                { label }
            }
        }
    };
    let hov_paint: PaintStyle = style! {
        Paint::Background(row_hov)
        Paint::Radius(Length::Number(geo.get_radius_sm()))
    }
    .get_paint();
    attach_chat_hover_paint(item_node, hov_paint);
    item_node
}

/// Anchors a top-layer `Position::Fixed` composer floating portal directly above `dock_id` within viewport safe bounds and below the top workspace header without disturbing sibling layout.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `(NodeId, NodeId)` - Anchor and floating portal handles `(dock_id, portal_id)`.
/// - `(Size, SafeAreaInsets, PlatformKind, f32)` - Active viewport metrics `(vp, safe, host_platform, kb_h)`.
/// - `(bool, Option<f32>)` - Sizing constraints `(match_dock_width, cap_max_h)`.
fn position_composer_floating_portal(
    tree: &mut SceneTree,
    nodes: (NodeId, NodeId),
    viewport: (Size, SafeAreaInsets, PlatformKind, f32),
    sizing: (bool, Option<f32>),
) {
    let (dock_id, portal_id): (NodeId, NodeId) = nodes;
    let (vp, safe, host_platform, kb_h): (Size, SafeAreaInsets, PlatformKind, f32) = viewport;
    let (match_dock_width, cap_max_h): (bool, Option<f32>) = sizing;
    let vp_w: f32 = vp.get_width().max(240.0);
    let vp_h: f32 = vp.get_height().max(240.0);
    let safe_l: f32 = safe.get_left().max(0.0);
    let safe_r: f32 = safe.get_right().max(0.0);
    let safe_t: f32 = safe.get_top().max(0.0);
    let safe_b: f32 = safe.get_bottom().max(0.0);
    let kb_clearance: f32 = if kb_h.is_finite() { kb_h.max(0.0) } else { 0.0 };
    let vp_mode: WorkspaceViewportMode = AgentClientState::classify_viewport(vp_w);
    let (hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry_for_platform(vp, safe, vp_mode, false, host_platform);
    let top_guard: f32 = hdr_h.max(safe_t) + 8.0;
    let (dock_x, dock_y, dock_w, pad_l, pad_r): (f32, f32, f32, f32, f32) = tree
        .get_node(dock_id)
        .map(|node: &SceneNode| {
            let b: Rect = tree
                .node_screen_bounds(dock_id)
                .unwrap_or_else(|| node.get_layout_box().get_bounds());
            let pad: Edges = node.style_ref().get_layout().get_padding();
            (
                b.get_x(),
                b.get_y(),
                b.get_width(),
                pad.get_left().max(0.0),
                pad.get_right().max(0.0),
            )
        })
        .unwrap_or((
            safe_l,
            vp_h - kb_clearance - 120.0,
            vp_w - safe_l - safe_r,
            12.0,
            12.0,
        ));
    let avail_w: f32 = (vp_w - safe_l - safe_r - 16.0).max(160.0);
    let inner_w: f32 = (dock_w - pad_l - pad_r).clamp(160.0, avail_w);
    let anchor_x: f32 =
        (dock_x + pad_l).clamp(safe_l + 8.0, (vp_w - safe_r - 168.0).max(safe_l + 8.0));
    let min_bottom: f32 = safe_b.max(kb_clearance) + 8.0;
    let bottom_offset: f32 = if dock_y > 0.0 {
        (vp_h - dock_y + CHAT_FLOATING_PORTAL_GAP_PX).max(min_bottom)
    } else {
        min_bottom + 120.0
    };
    let avail_above: f32 = (vp_h - bottom_offset - top_guard).max(96.0);
    let max_h: f32 = match cap_max_h {
        Some(cap) if cap.is_finite() && cap > 0.0 => avail_above.min(cap),
        _ => avail_above,
    };
    if let Some(node) = tree.get_node_mut(portal_id) {
        let lay: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
        let _: &mut LayoutStyle = lay
            .set_position(Position::Fixed)
            .set_left(Some(anchor_x))
            .set_right(None)
            .set_top(None)
            .set_bottom(Some(bottom_offset))
            .set_max_height(Length::Number(max_h));
        if match_dock_width {
            let _: &mut LayoutStyle = lay
                .set_width(Length::Number(inner_w))
                .set_max_width(Length::Number(inner_w));
        } else {
            let _: &mut LayoutStyle = lay
                .set_width(Length::Auto)
                .set_max_width(Length::Number(inner_w));
        }
    }
    if let Some(tray_id) = tree.children_iter(portal_id).next()
        && let Some(tray_node) = tree.get_node_mut(tray_id)
    {
        let tray_lay: &mut LayoutStyle = tray_node.get_mut_style().get_mut_layout();
        if tray_lay.get_max_height() != Length::Number(max_h) {
            let _: &mut LayoutStyle = tray_lay.set_max_height(Length::Number(max_h));
            let dirty_flags: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            tree.mark_dirty(tray_id, dirty_flags | DIRTY_PAINT);
        }
    }
}

/// Mounts the compact `+` popover menu offering Attach File, Camera, and Screen Share actions with `>= 44px` mobile touch targets.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<bool>` - Reactive popover open state signal closed on action selection.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted popover menu tray handle.
#[must_use]
fn mount_composer_plus_menu(
    state: &AgentClientState,
    menu_open_sig: Signal<bool>,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let loc: AppLocale = state.active_locale_untracked();
    let cam_on: bool = state.get_camera_active().get_untracked();
    let scr_on: bool = state.get_screen_share_active().get_untracked();
    let row_h: f32 = if is_compact {
        CHAT_PLUS_MENU_ROW_MOBILE_PX
    } else {
        CHAT_PLUS_MENU_ROW_DESKTOP_PX
    };
    let st_att: AgentClientState = state.clone();
    let active_suffix: &str = t(loc, I18N_KEY_MODELS_BADGE_ACTIVE);
    let attach_row: NodeId = mount_composer_plus_menu_row(
        ICON_KEY_FILES,
        t(loc, I18N_KEY_ATTACH_MODAL_TITLE).to_string(),
        t(loc, I18N_KEY_CHAT_A11Y_PLUS_ATTACH).to_string(),
        false,
        row_h,
        tokens,
        Rc::new(move || {
            let _: bool = menu_open_sig.set_if_changed(false);
            if Context::current().get_platform().is_mobile() {
                st_att.pick_attachment_file_native();
            } else {
                st_att.open_attach_file_sheet();
            }
        }),
    );
    let st_cam: AgentClientState = state.clone();
    let cam_base: &str = t(loc, I18N_KEY_VISION_CAMERA);
    let cam_lbl: String = if cam_on {
        format!("{cam_base} · {active_suffix}")
    } else {
        cam_base.to_string()
    };
    let cam_row: NodeId = mount_composer_plus_menu_row(
        ICON_KEY_CAMERA,
        cam_lbl,
        cam_base.to_string(),
        cam_on,
        row_h,
        tokens,
        Rc::new(move || {
            let _: bool = menu_open_sig.set_if_changed(false);
            let _: bool = st_cam.toggle_camera();
        }),
    );
    let st_scr: AgentClientState = state.clone();
    let scr_base: &str = t(loc, I18N_KEY_VISION_SCREEN_SHARE);
    let scr_lbl: String = if scr_on {
        format!("{scr_base} · {active_suffix}")
    } else {
        scr_base.to_string()
    };
    let scr_row: NodeId = mount_composer_plus_menu_row(
        ICON_KEY_SCREEN_SHARE,
        scr_lbl,
        scr_base.to_string(),
        scr_on,
        row_h,
        tokens,
        Rc::new(move || {
            let _: bool = menu_open_sig.set_if_changed(false);
            let _: bool = st_scr.toggle_screen_share();
        }),
    );
    let tray_style: Style = style! {
        Width::Size(if is_compact { Length::Percent(100.0) } else { Length::Number(220.0) })
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
        Height::Min(Length::Number(0.0))
        Flex::Shrink(FlexFactor::One)
    };
    let list_scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Space::Padding(Edges::new(
            4.0,
            if is_compact { 4.0 } else { DESKTOP_SCROLLBAR_GUTTER_PX },
            4.0,
            4.0,
        ))
        Layout::Overflow(Overflow::Scroll)
        Interact::StopScroll(Toggle::On)
        Height::Min(Length::Number(0.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
    };
    view! {
        column {
            style: tray_style
            role: A11yRole::Menu
            a11y_label: t(loc, I18N_KEY_CHAT_A11Y_PLUS_MENU).to_string()
            scroll {
                style: list_scroll_style
                { attach_row }
                { cam_row }
                { scr_row }
            }
        }
    }
}

/// Formats a context window capacity into a compact localized badge label (`128K ctx`, `1.0M ctx`).
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `u32` - Context window capacity in tokens (`0` falls back to [`DEFAULT_MODEL_CONTEXT_WINDOW`]).
///
/// # Returns
///
/// - `String` - Compact context window badge text.
#[must_use]
fn format_picker_ctx_window(loc: AppLocale, window_tokens: u32) -> String {
    let effective: u32 = if window_tokens > 0 {
        window_tokens
    } else {
        DEFAULT_MODEL_CONTEXT_WINDOW
    };
    if effective >= 1_000_000 {
        let millions: f64 = f64::from(effective) / 1_000_000.0;
        let formatted: String = format!("{millions:.1}");
        t_replace(
            loc,
            I18N_KEY_MODELS_CTX_M,
            &[(I18N_PH_VAL, formatted.as_str())],
        )
    } else if effective >= 1_000 {
        let formatted: String = (effective / 1_000).to_string();
        t_replace(
            loc,
            I18N_KEY_MODELS_CTX_K,
            &[(I18N_PH_VAL, formatted.as_str())],
        )
    } else {
        let formatted: String = effective.to_string();
        t_replace(
            loc,
            I18N_KEY_MODELS_CTX_N,
            &[(I18N_PH_VAL, formatted.as_str())],
        )
    }
}

/// Mounts a compact categorized section heading with a trailing item count pill inside the floating model picker.
///
/// # Arguments
///
/// - `String` - Localized section title text.
/// - `usize` - Matching model count displayed in the trailing pill.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted category header row handle.
#[must_use]
fn mount_model_picker_section_header(title: String, count: usize, tokens: ThemeTokens) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let header_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(6.0, 8.0, 3.0, 8.0))
        Flex::Shrink(FlexFactor::None)
    };
    let header_lbl_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(pal.get_muted_foreground())
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let count_badge: NodeId = view! {
        EuvBadge {
            label: count.to_string()
            tone: EuvTone::Neutral
            tokens: tokens
        }
    };
    view! {
        row {
            style: header_row_style
            text {
                style: header_lbl_style
                { title }
            }
            { count_badge }
        }
    }
}

/// Mounts one selectable local profile row inside the floating composer model-picker popover.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Configured local model profile displayed by this row.
/// - `bool` - Whether this profile is currently active.
/// - `Option<&str>` - Optional trailing badge label (for example `"Ephemeral"` when forwarding to a remote PC).
/// - `f32` - Row height in logical pixels.
/// - `AppLocale` - Active UI locale for localized active badge accessibility text.
/// - `ThemeTokens` - Active live design tokens.
/// - `Rc<dyn Fn()>` - Click callback activating this profile and dismissing the popover.
///
/// # Returns
///
/// - `NodeId` - Mounted model-picker profile row handle.
#[must_use]
fn mount_composer_model_picker_row(
    profile: &ModelProviderProfile,
    is_active: bool,
    trailing_badge: Option<&str>,
    row_h: f32,
    loc: AppLocale,
    tokens: ThemeTokens,
    on_click: Rc<dyn Fn()>,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let active_tint: Color = pal.get_primary().with_alpha(30);
    let active_surface: Color = ThemeTokens::blend_over(active_tint, pal.get_card());
    let (row_bg, row_fg, row_hov): (Color, Color, Color) = if is_active {
        (
            active_tint,
            pal.readable_foreground_with(pal.get_primary(), active_surface),
            pal.get_primary().with_alpha(48),
        )
    } else {
        (
            COLOR_TRANSPARENT,
            pal.readable_foreground_with(pal.get_foreground(), pal.get_card()),
            pal.get_muted(),
        )
    };
    let sub_surface_bg: Color = if is_active {
        active_surface
    } else {
        pal.get_card()
    };
    let sub_fg: Color = pal.readable_foreground_with(pal.get_muted_foreground(), sub_surface_bg);
    let icon_key: &'static str = if is_active {
        ICON_KEY_CHECK
    } else {
        ICON_KEY_CPU
    };
    let ic_style: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_ic = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let fg: Color = if is_active {
            let live_surf: Color =
                ThemeTokens::blend_over(lp.get_primary().with_alpha(30), lp.get_card());
            lp.readable_foreground_with(lp.get_primary(), live_surf)
        } else {
            lp.get_muted_foreground()
        };
        draw_exquisite_icon_by_key(icon_key, bounds, dl, fg);
    };
    let raw_name: &str = profile.get_name().trim();
    let raw_model: &str = profile.get_model_id().trim();
    let primary_label: String = if raw_name.is_empty() {
        raw_model.to_string()
    } else {
        raw_name.to_string()
    };
    let wire_lbl: &str = profile.get_wire_api().as_str();
    let ctx_lbl: String = format_picker_ctx_window(loc, profile.get_context_window());
    let subtitle: String = if raw_model.is_empty() || raw_model == primary_label.as_str() {
        format!("{wire_lbl} · {ctx_lbl}")
    } else {
        format!("{raw_model} · {wire_lbl} · {ctx_lbl}")
    };
    let base_a11y: String = if raw_model.is_empty() || raw_model == primary_label.as_str() {
        primary_label.clone()
    } else {
        format!("{primary_label} · {raw_model}")
    };
    let row_a11y: String = if is_active {
        format!("{base_a11y} · {}", t(loc, I18N_KEY_MODELS_BADGE_ACTIVE))
    } else {
        base_a11y
    };
    let text_col_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(1.0))
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
    };
    let title_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Medium })
        Text::Color(row_fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let sub_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Normal)
        Text::Color(sub_fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(row_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(10.0))
        Space::Padding(Edges::new(4.0, 10.0, 4.0, 10.0))
        Paint::Background(if is_active { row_bg } else { COLOR_TRANSPARENT })
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let item_node: NodeId = if let Some(badge_txt) = trailing_badge {
        let badge_node: NodeId = view! {
            EuvBadge {
                label: badge_txt.to_string()
                tone: if is_active { EuvTone::Primary } else { EuvTone::Neutral }
                tokens: tokens
            }
        };
        view! {
            row {
                style: row_style
                role: A11yRole::Button
                a11y_label: row_a11y
                on_click: move |_: &Event| {
                    on_click();
                }
                canvas {
                    style: ic_style
                    painter: paint_ic
                }
                column {
                    style: text_col_style
                    text {
                        style: title_style
                        { primary_label }
                    }
                    text {
                        style: sub_style
                        { subtitle }
                    }
                }
                { badge_node }
            }
        }
    } else {
        view! {
            row {
                style: row_style
                role: A11yRole::Button
                a11y_label: row_a11y
                on_click: move |_: &Event| {
                    on_click();
                }
                canvas {
                    style: ic_style
                    painter: paint_ic
                }
                column {
                    style: text_col_style
                    text {
                        style: title_style
                        { primary_label }
                    }
                    text {
                        style: sub_style
                        { subtitle }
                    }
                }
            }
        }
    };
    let hov_paint: PaintStyle = style! {
        Paint::Background(row_hov)
        Paint::Radius(Length::Number(geo.get_radius_sm()))
    }
    .get_paint();
    attach_chat_hover_paint(item_node, hov_paint);
    item_node
}

/// Mounts one selectable sanitized remote host model row inside the floating composer model-picker popover.
///
/// # Arguments
///
/// - `&RemoteModelCatalogEntry` - Sanitized remote host model descriptor.
/// - `bool` - Whether this remote model is currently selected for the active remote thread.
/// - `f32` - Row height in logical pixels.
/// - `AppLocale` - Active UI locale for localized host-active badge text.
/// - `ThemeTokens` - Active live design tokens.
/// - `Rc<dyn Fn()>` - Click callback binding this remote model to the active thread and dismissing the popover.
///
/// # Returns
///
/// - `NodeId` - Mounted remote model picker row handle.
#[must_use]
fn mount_composer_remote_model_picker_row(
    entry: &RemoteModelCatalogEntry,
    is_active: bool,
    row_h: f32,
    loc: AppLocale,
    tokens: ThemeTokens,
    on_click: Rc<dyn Fn()>,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let active_tint: Color = pal.get_primary().with_alpha(30);
    let active_surface: Color = ThemeTokens::blend_over(active_tint, pal.get_card());
    let (row_bg, row_fg, row_hov): (Color, Color, Color) = if is_active {
        (
            active_tint,
            pal.readable_foreground_with(pal.get_primary(), active_surface),
            pal.get_primary().with_alpha(48),
        )
    } else {
        (
            COLOR_TRANSPARENT,
            pal.readable_foreground_with(pal.get_foreground(), pal.get_card()),
            pal.get_muted(),
        )
    };
    let sub_surface_bg: Color = if is_active {
        active_surface
    } else {
        pal.get_card()
    };
    let sub_fg: Color = pal.readable_foreground_with(pal.get_muted_foreground(), sub_surface_bg);
    let icon_key: &'static str = if is_active {
        ICON_KEY_CHECK
    } else {
        ICON_KEY_MODELS
    };
    let ic_style: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_ic = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let fg: Color = if is_active {
            let live_surf: Color =
                ThemeTokens::blend_over(lp.get_primary().with_alpha(30), lp.get_card());
            lp.readable_foreground_with(lp.get_primary(), live_surf)
        } else {
            lp.get_muted_foreground()
        };
        draw_exquisite_icon_by_key(icon_key, bounds, dl, fg);
    };
    let raw_name: &str = entry.get_display_name().trim();
    let raw_model: &str = entry.get_model_id().trim();
    let primary_label: String = if raw_name.is_empty() {
        raw_model.to_string()
    } else {
        raw_name.to_string()
    };
    let wire_lbl: &str = entry.get_wire_api().as_str();
    let ctx_lbl: String = format_picker_ctx_window(loc, entry.get_context_window());
    let subtitle: String = if raw_model.is_empty() || raw_model == primary_label.as_str() {
        format!("{wire_lbl} · {ctx_lbl}")
    } else {
        format!("{raw_model} · {wire_lbl} · {ctx_lbl}")
    };
    let row_a11y: String = format!("{primary_label} · {subtitle}");
    let text_col_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(1.0))
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
    };
    let title_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Medium })
        Text::Color(row_fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let sub_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Normal)
        Text::Color(sub_fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Interact::PointerEvents(PointerEvents::None)
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(row_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(10.0))
        Space::Padding(Edges::new(4.0, 10.0, 4.0, 10.0))
        Paint::Background(if is_active { row_bg } else { COLOR_TRANSPARENT })
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let item_node: NodeId = if entry.get_is_active() {
        let host_badge: NodeId = view! {
            EuvBadge {
                label: t(loc, I18N_KEY_MODEL_PICKER_BADGE_HOST_ACTIVE).to_string()
                tone: if is_active { EuvTone::Primary } else { EuvTone::Neutral }
                tokens: tokens
            }
        };
        view! {
            row {
                style: row_style
                role: A11yRole::Button
                a11y_label: row_a11y
                on_click: move |_: &Event| {
                    on_click();
                }
                canvas {
                    style: ic_style
                    painter: paint_ic
                }
                column {
                    style: text_col_style
                    text {
                        style: title_style
                        { primary_label }
                    }
                    text {
                        style: sub_style
                        { subtitle }
                    }
                }
                { host_badge }
            }
        }
    } else {
        view! {
            row {
                style: row_style
                role: A11yRole::Button
                a11y_label: row_a11y
                on_click: move |_: &Event| {
                    on_click();
                }
                canvas {
                    style: ic_style
                    painter: paint_ic
                }
                column {
                    style: text_col_style
                    text {
                        style: title_style
                        { primary_label }
                    }
                    text {
                        style: sub_style
                        { subtitle }
                    }
                }
            }
        }
    };
    let hov_paint: PaintStyle = style! {
        Paint::Background(row_hov)
        Paint::Radius(Length::Number(geo.get_radius_sm()))
    }
    .get_paint();
    attach_chat_hover_paint(item_node, hov_paint);
    item_node
}

/// Mounts the scrollable floating model-picker popover list above the chat composer with instant search, categorized Remote vs Local Ephemeral Forward sections, refresh sync controls, and a privacy assurance footer.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `Signal<bool>` - Reactive model-picker open state signal closed on selection or dismissal.
/// - `bool` - `true` on compact mobile viewports.
/// - `ThemeTokens` - Active live design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted floating model-picker tray handle.
#[must_use]
fn mount_composer_model_picker_menu(
    state: &AgentClientState,
    picker_open_sig: Signal<bool>,
    is_compact: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let loc: AppLocale = state.active_locale_untracked();
    let active_target: ThreadExecutionTarget = state.get_active_thread_target().get_untracked();
    let remote_peer_opt: Option<(String, String)> = match active_target {
        ThreadExecutionTarget::RemotePc { pc_id, pc_name } => Some((pc_id, pc_name)),
        ThreadExecutionTarget::Local => None,
    };
    let row_h: f32 = if is_compact {
        CHAT_MODEL_PICKER_ROW_MOBILE_PX
    } else {
        CHAT_MODEL_PICKER_ROW_DESKTOP_PX
    };
    let cap_h: f32 = if is_compact {
        CHAT_MODEL_PICKER_MAX_H_MOBILE_PX
    } else {
        CHAT_MODEL_PICKER_MAX_H_DESKTOP_PX
    };
    let footer_row_h: f32 = if is_compact {
        CHAT_PLUS_MENU_ROW_MOBILE_PX
    } else {
        CHAT_PLUS_MENU_ROW_DESKTOP_PX
    };
    let border_w: f32 = geo.get_border_width();
    let divider_h: f32 = border_w.max(1.0);
    let extra_privacy_h: f32 = if remote_peer_opt.is_some() {
        CHAT_MODEL_PICKER_PRIVACY_RESERVE_PX
    } else {
        0.0
    };
    let footer_reserve_h: f32 = border_w * 2.0
        + divider_h * 2.0
        + footer_row_h
        + CHAT_MODEL_PICKER_HEADER_RESERVE_PX
        + extra_privacy_h
        + 8.0;
    let list_max_h: f32 = (cap_h - footer_reserve_h).max(110.0);
    let search_sig: Signal<String> = state.get_model_picker_search_query();
    let search_input_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
    };
    let search_input: NodeId = view! {
        EuvInput {
            value: search_sig
            placeholder: t(loc, I18N_KEY_MODEL_PICKER_SEARCH_PLACEHOLDER).to_string()
            tokens: tokens
            style: search_input_style
        }
    };
    let header_bar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(6.0, 8.0, 6.0, 8.0))
        Flex::Shrink(FlexFactor::None)
    };
    let top_header: NodeId = if let Some((ref pc_id, _)) = remote_peer_opt {
        let st_refresh: AgentClientState = state.clone();
        let refresh_pc_id: String = pc_id.clone();
        let refresh_btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Shrink(FlexFactor::None)
        };
        let refresh_btn: NodeId = view! {
            EuvButton {
                label: t(loc, I18N_KEY_MODEL_PICKER_REFRESH).to_string()
                tokens: tokens
                outline()
                small()
                style: refresh_btn_style
                on_click: move |_: &Event| {
                    st_refresh.refresh_remote_models_for_peer(&refresh_pc_id, true);
                }
            }
        };
        let loading_sig: Signal<bool> = state.get_remote_model_catalog_loading();
        let err_sig: Signal<String> = state.get_remote_model_catalog_error();
        let entries_sig: Signal<Vec<RemoteModelCatalogEntry>> =
            state.get_remote_model_catalog_entries();
        let build_sync_pill = move || -> Vec<NodeId> {
            let is_loading: bool = loading_sig.get();
            let err_text: String = err_sig.get();
            let has_entries: bool = !entries_sig.with_ref(Vec::is_empty);
            let (pill_label, pill_tone): (String, EuvTone) = if is_loading {
                (
                    t(loc, I18N_KEY_MODEL_PICKER_SYNCING).to_string(),
                    EuvTone::Neutral,
                )
            } else if !err_text.trim().is_empty() {
                (
                    t(loc, I18N_KEY_CHAT_REMOTE_OFFLINE).to_string(),
                    EuvTone::Destructive,
                )
            } else if has_entries {
                (
                    t(loc, I18N_KEY_MODEL_PICKER_SYNCED).to_string(),
                    EuvTone::Primary,
                )
            } else {
                return Vec::new();
            };
            vec![view! {
                EuvBadge {
                    label: pill_label
                    tone: pill_tone
                    tokens: tokens
                }
            }]
        };
        let sync_pill_host_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::Shrink(FlexFactor::None)
        };
        view! {
            row {
                style: header_bar_style
                { search_input }
                { refresh_btn }
                row {
                    style: sync_pill_host_style
                    bind_children: build_sync_pill
                }
            }
        }
    } else {
        view! {
            row {
                style: header_bar_style
                { search_input }
            }
        }
    };
    let st_list: AgentClientState = state.clone();
    let remote_peer_for_list: Option<(String, String)> = remote_peer_opt.clone();
    let build_picker_rows = move || -> Vec<NodeId> {
        let query_raw: String = search_sig.get();
        let query: String = query_raw.trim().to_ascii_lowercase();
        let store: ModelConfigStore = st_list.get_model_store().get();
        let thread_active_id: String = st_list.get_active_thread_model_profile_id().get();
        let active_local_id: &str = if !thread_active_id.is_empty() {
            thread_active_id.as_str()
        } else {
            store.get_active_profile_id().as_str()
        };
        let empty_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(8.0, 10.0, 8.0, 10.0))
            Text::Size(Length::Number(12.0))
            Text::Color(pal.get_muted_foreground())
        };
        let filtered_local: Vec<&ModelProviderProfile> = store
            .get_profiles()
            .iter()
            .filter(|p: &&ModelProviderProfile| {
                query.is_empty()
                    || p.get_name().to_ascii_lowercase().contains(&query)
                    || p.get_model_id().to_ascii_lowercase().contains(&query)
                    || p.get_id().to_ascii_lowercase().contains(&query)
                    || p.get_wire_api()
                        .as_str()
                        .to_ascii_lowercase()
                        .contains(&query)
            })
            .collect();
        if let Some((ref pc_id, ref pc_name)) = remote_peer_for_list {
            let model_source: ThreadModelSource = st_list.get_active_thread_model_source().get();
            let remote_entries: Vec<RemoteModelCatalogEntry> =
                st_list.get_remote_model_catalog_entries().get();
            let is_loading: bool = st_list.get_remote_model_catalog_loading().get();
            let filtered_remote: Vec<&RemoteModelCatalogEntry> = remote_entries
                .iter()
                .filter(|e: &&RemoteModelCatalogEntry| {
                    query.is_empty()
                        || e.get_display_name().to_ascii_lowercase().contains(&query)
                        || e.get_model_id().to_ascii_lowercase().contains(&query)
                        || e.get_profile_id().to_ascii_lowercase().contains(&query)
                        || e.get_wire_api()
                            .as_str()
                            .to_ascii_lowercase()
                            .contains(&query)
                })
                .collect();
            let mut rows: Vec<NodeId> =
                Vec::with_capacity(filtered_remote.len() + filtered_local.len() + 4);
            let remote_cat_title: String = t_replace(
                loc,
                I18N_KEY_MODEL_PICKER_CAT_REMOTE,
                &[(I18N_PH_NAME, pc_name.as_str())],
            );
            rows.push(mount_model_picker_section_header(
                remote_cat_title,
                filtered_remote.len(),
                tokens,
            ));
            if remote_entries.is_empty() && !is_loading {
                let empty_box_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Column)
                    Flex::AlignItems(AlignItems::Start)
                    Space::Gap(Length::Number(SPACE_XS))
                    Space::Padding(Edges::new(8.0, 10.0, 8.0, 10.0))
                    Paint::Background(pal.get_muted().with_alpha(90))
                    Paint::Radius(Length::Number(geo.get_radius_sm()))
                    Flex::Shrink(FlexFactor::None)
                };
                let st_retry: AgentClientState = st_list.clone();
                let retry_pc: String = pc_id.clone();
                let retry_btn: NodeId = view! {
                    EuvButton {
                        label: t(loc, I18N_KEY_MODEL_PICKER_REFRESH).to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: move |_: &Event| {
                            st_retry.refresh_remote_models_for_peer(&retry_pc, true);
                        }
                    }
                };
                rows.push(view! {
                    column {
                        style: empty_box_style
                        text {
                            style: empty_st
                            { t(loc, I18N_KEY_MODEL_PICKER_REMOTE_EMPTY) }
                        }
                        { retry_btn }
                    }
                });
            } else if filtered_remote.is_empty() && !is_loading {
                rows.push(view! {
                    text {
                        style: empty_st
                        { t(loc, I18N_KEY_MODEL_PICKER_NO_MATCH) }
                    }
                });
            } else {
                for entry in filtered_remote.into_iter() {
                    let is_selected_remote: bool = match &model_source {
                        ThreadModelSource::Remote {
                            pc_id: src_pc,
                            profile_id,
                        } if src_pc.as_str() == pc_id.as_str() => {
                            if profile_id.trim().is_empty() {
                                entry.get_is_active()
                            } else {
                                entry.get_profile_id().as_str() == profile_id.as_str()
                            }
                        }
                        _ => false,
                    };
                    let target_pc: String = pc_id.clone();
                    let target_pid: String = entry.get_profile_id().clone();
                    let st_pick_remote: AgentClientState = st_list.clone();
                    rows.push(mount_composer_remote_model_picker_row(
                        entry,
                        is_selected_remote,
                        row_h,
                        loc,
                        tokens,
                        Rc::new(move || {
                            let _: bool = picker_open_sig.set_if_changed(false);
                            let _: bool =
                                st_pick_remote.select_thread_remote_model(&target_pc, &target_pid);
                        }),
                    ));
                }
            }
            let local_cat_title: String =
                t(loc, I18N_KEY_MODEL_PICKER_CAT_LOCAL_EPHEMERAL).to_string();
            rows.push(mount_model_picker_section_header(
                local_cat_title,
                filtered_local.len(),
                tokens,
            ));
            if store.get_profiles().is_empty() {
                rows.push(view! {
                    text {
                        style: empty_st
                        { t(loc, I18N_KEY_MODELS_EMPTY_TITLE) }
                    }
                });
            } else if filtered_local.is_empty() {
                rows.push(view! {
                    text {
                        style: empty_st
                        { t(loc, I18N_KEY_MODEL_PICKER_NO_MATCH) }
                    }
                });
            } else {
                let is_local_source: bool = matches!(model_source, ThreadModelSource::Local);
                let ephemeral_badge: &str = t(loc, I18N_KEY_MODEL_PICKER_BADGE_EPHEMERAL);
                for profile in filtered_local.into_iter() {
                    let is_active: bool =
                        is_local_source && profile.get_id().as_str() == active_local_id;
                    let pid: String = profile.get_id().clone();
                    let st_pick: AgentClientState = st_list.clone();
                    rows.push(mount_composer_model_picker_row(
                        profile,
                        is_active,
                        Some(ephemeral_badge),
                        row_h,
                        loc,
                        tokens,
                        Rc::new(move || {
                            let _: bool = picker_open_sig.set_if_changed(false);
                            let _: bool = st_pick.select_thread_model_profile(&pid);
                        }),
                    ));
                }
            }
            return rows;
        }
        let mut rows: Vec<NodeId> = Vec::with_capacity(filtered_local.len().max(1));
        if store.get_profiles().is_empty() {
            rows.push(view! {
                text {
                    style: empty_st
                    { t(loc, I18N_KEY_MODELS_EMPTY_TITLE) }
                }
            });
        } else if filtered_local.is_empty() {
            rows.push(view! {
                text {
                    style: empty_st
                    { t(loc, I18N_KEY_MODEL_PICKER_NO_MATCH) }
                }
            });
        } else {
            for profile in filtered_local.into_iter() {
                let is_active: bool = profile.get_id().as_str() == active_local_id;
                let pid: String = profile.get_id().clone();
                let st_pick: AgentClientState = st_list.clone();
                rows.push(mount_composer_model_picker_row(
                    profile,
                    is_active,
                    None,
                    row_h,
                    loc,
                    tokens,
                    Rc::new(move || {
                        let _: bool = picker_open_sig.set_if_changed(false);
                        let _: bool = st_pick.select_thread_model_profile(&pid);
                    }),
                ));
            }
        }
        rows
    };
    let st_privacy: AgentClientState = state.clone();
    let is_remote_picker: bool = remote_peer_opt.is_some();
    let build_privacy_footer = move || -> Vec<NodeId> {
        if !is_remote_picker {
            return Vec::new();
        }
        let source: ThreadModelSource = st_privacy.get_active_thread_model_source().get();
        let active_lease: Option<(String, String)> = st_privacy.get_active_ephemeral_lease().get();
        if !matches!(source, ThreadModelSource::Local) && active_lease.is_none() {
            return Vec::new();
        }
        let note_bg: Color =
            ThemeTokens::blend_over(pal.get_primary().with_alpha(20), pal.get_card());
        let note_fg: Color = pal.readable_foreground_with(pal.get_foreground(), note_bg);
        let strip_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::new(6.0, 8.0, 6.0, 8.0))
            Paint::Background(note_bg)
            Paint::Border(Border::new(border_w, pal.get_primary().with_alpha(80)))
            Paint::Radius(Length::Number(geo.get_radius_sm()))
            Flex::Shrink(FlexFactor::None)
        };
        let note_txt_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.0))
            Text::Color(note_fg)
        };
        if active_lease.is_some() {
            let st_revoke: AgentClientState = st_privacy.clone();
            let revoke_btn: NodeId = view! {
                EuvButton {
                    label: t(loc, I18N_KEY_MODEL_PICKER_REVOKE_LEASE).to_string()
                    tokens: tokens
                    destructive()
                    small()
                    on_click: move |_: &Event| {
                        st_revoke.revoke_active_ephemeral_lease();
                    }
                }
            };
            vec![view! {
                column {
                    style: strip_style
                    text {
                        style: note_txt_style
                        { t(loc, I18N_KEY_MODEL_PICKER_PRIVACY_NOTE) }
                    }
                    { revoke_btn }
                }
            }]
        } else {
            vec![view! {
                column {
                    style: strip_style
                    text {
                        style: note_txt_style
                        { t(loc, I18N_KEY_MODEL_PICKER_PRIVACY_NOTE) }
                    }
                }
            }]
        }
    };
    let st_add: AgentClientState = state.clone();
    let add_row: NodeId = mount_composer_plus_menu_row(
        ICON_KEY_PLUS,
        t(loc, I18N_KEY_MODELS_BTN_ADD).to_string(),
        t(loc, I18N_KEY_CHAT_BTN_CONFIG_MODEL).to_string(),
        false,
        footer_row_h,
        tokens,
        Rc::new(move || {
            let _: bool = picker_open_sig.set_if_changed(false);
            st_add.open_models_settings();
        }),
    );
    let tray_style: Style = style! {
        Width::Size(if is_compact {
            Length::Percent(100.0)
            } else {
                Length::Number(CHAT_MODEL_PICKER_WIDTH_DESKTOP_PX)
        })
        Height::Max(Length::Number(cap_h))
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_card())
        Paint::Border(Border::new(border_w, pal.get_border()))
        Paint::Radius(Length::Number(geo.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::One)
    };
    let list_scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Max(Length::Number(list_max_h))
        Height::Min(Length::Number(0.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(2.0))
        Space::Padding(Edges::new(
            4.0,
            if is_compact { 4.0 } else { DESKTOP_SCROLLBAR_GUTTER_PX },
            4.0,
            4.0,
        ))
        Layout::Overflow(Overflow::Scroll)
        Interact::StopScroll(Toggle::On)
    };
    let divider_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(divider_h))
        Paint::Background(pal.get_border().with_alpha(160))
        Flex::Shrink(FlexFactor::None)
    };
    let footer_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Space::Padding(Edges::new(4.0, 6.0, 4.0, 6.0))
        Flex::Shrink(FlexFactor::None)
    };
    let privacy_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let scroll_list: NodeId = view! {
        scroll {
            style: list_scroll_style
            bind_children: build_picker_rows
        }
    };
    let tray: NodeId = view! {
        column {
            style: tray_style
            role: A11yRole::Menu
            a11y_label: t(loc, I18N_KEY_MODELS_TITLE).to_string()
            { top_header }
            view {
                style: divider_style
            }
            { scroll_list }
            view {
                style: divider_style
            }
            column {
                style: footer_wrap_style
                column {
                    style: privacy_host_style
                    bind_children: build_privacy_footer
                }
                { add_row }
            }
        }
    };
    tray
}

/// Hashes one [`ChatTimelineSegment`] directly into `hasher` without intermediate heap formatting.
///
/// # Arguments
///
/// - `&ChatTimelineSegment` - Timeline segment to hash.
/// - `&mut DefaultHasher` - Destination fingerprint hasher.
fn hash_chat_timeline_segment(seg: &ChatTimelineSegment, hasher: &mut DefaultHasher) {
    match seg {
        ChatTimelineSegment::Reasoning { text } => {
            1u8.hash(hasher);
            text.hash(hasher);
        }
        ChatTimelineSegment::Text { markdown } => {
            2u8.hash(hasher);
            markdown.hash(hasher);
        }
        ChatTimelineSegment::Call { call_id } => {
            3u8.hash(hasher);
            call_id.hash(hasher);
        }
        ChatTimelineSegment::DynamicBlock { block_index } => {
            4u8.hash(hasher);
            block_index.hash(hasher);
        }
    }
}

/// Computes a deterministic render fingerprint for one persisted chat message so unchanged rows keep their mounted `NodeId` subtrees across unrelated message appends without heap formatting allocations.
///
/// # Arguments
///
/// - `&ChatMessageData` - Persisted chat message payload.
/// - `Option<&Vec<DynamicUiBlock>>` - Optional mounted dynamic UI blocks for this message.
/// - `Option<&String>` - Optional persisted reasoning text for this message.
/// - `Option<&Vec<ChatTimelineSegment>>` - Optional chronological timeline segments for this message.
/// - `&[&AgentCallRecord]` - Pre-indexed call records belonging exclusively to this message.
/// - `(bool, bool, bool, bool)` - Display posture `(show_reasoning, show_calls, show_msg_tokens, is_compact)`.
/// - `ThemeKey` - Active `(DesignScheme, ThemeMode)` key.
///
/// # Returns
///
/// - `u64` - Stable 64-bit fingerprint capturing all inputs that affect this message's mounted subtree.
#[must_use]
pub(crate) fn compute_chat_message_render_fingerprint(
    msg: &ChatMessageData,
    blocks_opt: Option<&Vec<DynamicUiBlock>>,
    reasoning_opt: Option<&String>,
    timeline_opt: Option<&Vec<ChatTimelineSegment>>,
    msg_calls: &[&AgentCallRecord],
    flags: (bool, bool, bool, bool),
    theme_key: ThemeKey,
) -> u64 {
    let mut hasher: DefaultHasher = DefaultHasher::new();
    let (show_reasoning, show_calls, show_msg_tokens, is_compact): (bool, bool, bool, bool) = flags;
    msg.get_id().hash(&mut hasher);
    let role_tag: u8 = match msg.get_role() {
        ChatRole::User => 1,
        ChatRole::Assistant => 2,
        ChatRole::System => 3,
    };
    role_tag.hash(&mut hasher);
    msg.get_author().hash(&mut hasher);
    msg.get_timestamp().hash(&mut hasher);
    msg.get_content().hash(&mut hasher);
    msg.get_token_usage().hash(&mut hasher);
    msg.get_is_streaming().hash(&mut hasher);
    msg.get_attachments().len().hash(&mut hasher);
    for att in msg.get_attachments().iter() {
        att.get_name().hash(&mut hasher);
        att.get_mime().hash(&mut hasher);
        att.get_size_label().hash(&mut hasher);
    }
    msg.get_citations().len().hash(&mut hasher);
    msg.get_tool_calls().len().hash(&mut hasher);
    show_reasoning.hash(&mut hasher);
    show_calls.hash(&mut hasher);
    show_msg_tokens.hash(&mut hasher);
    is_compact.hash(&mut hasher);
    theme_key.hash(&mut hasher);
    if let Some(blocks) = blocks_opt {
        blocks.len().hash(&mut hasher);
        let mut sink: HasherFmtSink<'_> = HasherFmtSink {
            hasher: &mut hasher,
        };
        let _: fmt::Result = fmt::Write::write_fmt(&mut sink, format_args!("{blocks:?}"));
    }
    if show_reasoning && let Some(reasoning) = reasoning_opt {
        reasoning.hash(&mut hasher);
    }
    if let Some(timeline) = timeline_opt {
        timeline.len().hash(&mut hasher);
        for seg in timeline.iter() {
            hash_chat_timeline_segment(seg, &mut hasher);
        }
    }
    if show_calls {
        for rec in msg_calls.iter() {
            rec.get_id().hash(&mut hasher);
            rec.get_status().badge_label().hash(&mut hasher);
            rec.get_duration_ms().hash(&mut hasher);
            rec.get_output_text().len().hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// Computes a compact structural fingerprint for the active streaming slot so pure text and reasoning deltas update persistent signals in place without triggering `bind_children` subtree teardown.
///
/// # Arguments
///
/// - `bool` - `true` while an assistant turn is actively streaming.
/// - `ChatOutputLevel` - Active verbosity level controlling reasoning and tool-call visibility.
/// - `&[ChatTimelineSegment]` - Chronological live streaming timeline segments.
/// - `bool` - `true` when legacy flat `stream_content` is non-empty.
/// - `bool` - `true` when legacy flat `stream_reasoning` is non-empty.
/// - `&[&AgentCallRecord]` - Active live tool-call records.
/// - `&[DynamicUiBlock]` - Active live dynamic UI blocks.
///
/// # Returns
///
/// - `Vec<String>` - Structural key list that changes only when segments, calls, or visibility structurally change.
#[must_use]
fn compute_streaming_slot_structure(
    is_streaming: bool,
    output_level: ChatOutputLevel,
    timeline: &[ChatTimelineSegment],
    has_flat_text: bool,
    has_flat_reasoning: bool,
    live_calls: &[&AgentCallRecord],
    dyn_blocks: &[DynamicUiBlock],
) -> Vec<String> {
    if !is_streaming {
        return Vec::new();
    }
    let show_reasoning: bool = output_level.shows_reasoning();
    let show_calls: bool = output_level.shows_tool_calls();
    let mut keys: Vec<String> = Vec::with_capacity(timeline.len() + live_calls.len() + 2);
    keys.push(format!("{show_reasoning}:{show_calls}"));
    if !timeline.is_empty() {
        let call_status_map: BTreeMap<&str, (AgentCallStatus, u64)> = live_calls
            .iter()
            .map(|r: &&AgentCallRecord| {
                let stable_ms: u64 = if r.get_status() == AgentCallStatus::Running {
                    0
                } else {
                    r.get_duration_ms()
                };
                (r.get_id().as_str(), (r.get_status(), stable_ms))
            })
            .collect();
        let mut seen_call_ids: BTreeSet<&str> = BTreeSet::new();
        for (idx, seg) in timeline.iter().enumerate() {
            match seg {
                ChatTimelineSegment::Text { markdown } => {
                    if !markdown.trim().is_empty() {
                        keys.push(format!("{CHAT_STREAM_STRUCT_TEXT}:{idx}"));
                    }
                }
                ChatTimelineSegment::Reasoning { text } => {
                    if show_reasoning && !text.trim().is_empty() {
                        keys.push(format!("{CHAT_STREAM_STRUCT_REASONING}:{idx}"));
                    }
                }
                ChatTimelineSegment::Call { call_id } => {
                    if show_calls {
                        let _: bool = seen_call_ids.insert(call_id.as_str());
                        let st_tag: String = call_status_map
                            .get(call_id.as_str())
                            .map(|(st, ms): &(AgentCallStatus, u64)| {
                                format!("{}:{ms}", st.badge_label())
                            })
                            .unwrap_or_default();
                        keys.push(format!("{CHAT_STREAM_STRUCT_CALL}:{call_id}:{st_tag}"));
                    }
                }
                ChatTimelineSegment::DynamicBlock { block_index } => {
                    if let Some(blk) = dyn_blocks.get(*block_index)
                        && !matches!(blk, DynamicUiBlock::ApprovalGate { .. })
                    {
                        keys.push(format!("{CHAT_STREAM_STRUCT_BLOCK}:{block_index}"));
                    }
                }
            }
        }
        if show_calls {
            for rec in live_calls.iter() {
                if !seen_call_ids.insert(rec.get_id().as_str()) {
                    continue;
                }
                let stable_ms: u64 = if rec.get_status() == AgentCallStatus::Running {
                    0
                } else {
                    rec.get_duration_ms()
                };
                keys.push(format!(
                    "{CHAT_STREAM_STRUCT_CALL}:{}:{}:{stable_ms}",
                    rec.get_id(),
                    rec.get_status().badge_label()
                ));
            }
        }
        if keys.len() == 1 {
            keys.push(CHAT_STREAM_STRUCT_WORKING.to_string());
        }
        return keys;
    }
    keys.push(CHAT_STREAM_STRUCT_FLAT.to_string());
    if show_reasoning && has_flat_reasoning {
        keys.push(CHAT_STREAM_STRUCT_REASONING.to_string());
    }
    if show_calls {
        for rec in live_calls.iter() {
            let stable_ms: u64 = if rec.get_status() == AgentCallStatus::Running {
                0
            } else {
                rec.get_duration_ms()
            };
            keys.push(format!(
                "{CHAT_STREAM_STRUCT_CALL}:{}:{}:{stable_ms}",
                rec.get_id(),
                rec.get_status().badge_label()
            ));
        }
    }
    for (idx, blk) in dyn_blocks.iter().enumerate() {
        if !matches!(blk, DynamicUiBlock::ApprovalGate { .. }) {
            keys.push(format!("{CHAT_STREAM_STRUCT_BLOCK}:{idx}"));
        }
    }
    if has_flat_text {
        keys.push(CHAT_STREAM_STRUCT_TEXT.to_string());
    } else if keys.len() == 2 {
        keys.push(CHAT_STREAM_STRUCT_WORKING.to_string());
    }
    keys
}

/// Renders the primary Chat panel backing [`ChatPanel`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - `true` on compact mobile screens.
/// - `f32` - Active viewport logical height in pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted chat stage column handle.
#[must_use]
pub(crate) fn render_chat_panel(
    state: &AgentClientState,
    tokens: ThemeTokens,
    is_compact: bool,
    _vp_height: f32,
) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = EuvHooks::use_window();
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let kb_vis_sig: Signal<bool> = Context::current().get_keyboard_visible();
    let kb_h_sig: Signal<f32> = Context::current().get_keyboard_height();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let prefs_sig: Signal<UserPreferences> = state.get_user_preferences();
    let init_prefs: UserPreferences = prefs_sig.get_untracked();
    let messages_sig: Signal<Vec<ChatMessageData>> = state.get_chat_messages();
    let msg_blocks_sig: Signal<BTreeMap<String, Vec<DynamicUiBlock>>> = state.get_message_blocks();
    let msg_reasonings_sig: Signal<BTreeMap<String, String>> = state.get_message_reasonings();
    let msg_timelines_sig: Signal<BTreeMap<String, Vec<ChatTimelineSegment>>> =
        state.get_message_timelines();
    let call_records_sig: Signal<Vec<AgentCallRecord>> = state.get_thread_call_records();
    let charter_sig: Signal<TaskCharter> = state.get_task_charter();
    let coord_metrics_sig: Signal<CoordinationMetrics> = state.get_coordination_metrics();
    let blackboard_sig: Signal<CoordinationBlackboardSnapshot> = state.get_blackboard_snapshot();
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let chrome_hidden_sig: Signal<bool> = state.get_chrome_hidden();
    let expanded_reasonings_sig: Signal<BTreeSet<String>> = Signal::new(BTreeSet::new());
    let live_reasoning_toggled_sig: Signal<BTreeSet<String>> = Signal::new(BTreeSet::new());
    let live_reasoning_scrolls: ReasoningScrollMap = Rc::new(RefCell::new(BTreeMap::new()));
    let visible_window_sig: Signal<usize> = Signal::new(CHAT_MESSAGE_WINDOW_INITIAL);
    let prog_sig: Signal<ProgressiveContextState> = state.get_progressive_state();
    let active_target_sig: Signal<ThreadExecutionTarget> = state.get_active_thread_target();
    let paired_pcs_sig: Signal<Vec<PairedPcProfile>> = state.get_paired_pcs();
    let inspector_tab_sig: Signal<Option<ChatInspectorTab>> = state.get_chat_inspector_tab();
    let streaming_sig: Signal<bool> = state.get_composer_streaming();
    let stream_content_sig: Signal<String> = state.get_streaming_msg_content();
    let stream_reasoning_sig: Signal<String> = state.get_streaming_reasoning_content();
    let stream_calls_sig: Signal<Vec<AgentCallRecord>> = state.get_streaming_call_records();
    let stream_dyn_blocks_sig: Signal<Vec<DynamicUiBlock>> = state.get_streaming_dynamic_blocks();
    let stream_timeline_sig: Signal<Vec<ChatTimelineSegment>> = state.get_streaming_timeline();
    let pending_attachments_sig: Signal<Vec<LlmMediaAttachment>> = state.get_pending_attachments();
    let stream_author_sig: Signal<String> = state.get_streaming_msg_author();
    let store_sig: Signal<ModelConfigStore> = state.get_model_store();
    let snaps_sig: Signal<Vec<PluginStatusSnapshot>> = state.get_plugin_snapshots();
    let raw_telemetry_sig: Signal<String> = state.get_composer_telemetry();
    let filtered_telemetry_sig: Signal<String> = Signal::new(filter_composer_telemetry(
        &raw_telemetry_sig.get_untracked(),
        init_prefs.get_telemetry(),
    ));
    let persisted_calls_memo: Memo<Vec<AgentCallRecord>> = Memo::new(move || {
        call_records_sig
            .get()
            .into_iter()
            .filter(|rec: &AgentCallRecord| !rec.get_message_id().is_empty())
            .collect()
    });
    let stream_display_memo: Memo<(ChatOutputLevel, bool)> = Memo::new(move || {
        let p: UserPreferences = prefs_sig.get();
        let lvl: ChatOutputLevel = p.get_output_level();
        let show_tok: bool =
            lvl.shows_message_tokens() && p.get_telemetry().get_show_message_tokens();
        (lvl, show_tok)
    });
    let fs_parking_style: Style = style! {
        Layout::Position(Position::Absolute)
        Width::Size(Length::Number(0.0))
        Height::Size(Length::Number(0.0))
        Layout::Display(Display::Flex)
        Layout::Overflow(Overflow::Hidden)
        Paint::Opacity(Opacity::Number(1.0))
        Interact::PointerEvents(PointerEvents::Auto)
    };
    let fs_parking_host: NodeId = view! {
        view {
            style: fs_parking_style
        }
    };
    let msg_subtree_cache: MessageSubtreeCache = Rc::new(RefCell::new(HashMap::new()));
    let st_stream: AgentClientState = state.clone();
    let build_message_stream = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let messages: Vec<ChatMessageData> = messages_sig.get();
        let blocks_map: BTreeMap<String, Vec<DynamicUiBlock>> = msg_blocks_sig.get();
        let reasonings_map: BTreeMap<String, String> = msg_reasonings_sig.get();
        let timelines_map: BTreeMap<String, Vec<ChatTimelineSegment>> = msg_timelines_sig.get();
        let all_calls: Vec<AgentCallRecord> = persisted_calls_memo.get();
        let call_index: BTreeMap<&str, &AgentCallRecord> = all_calls
            .iter()
            .map(|rec: &AgentCallRecord| (rec.get_id().as_str(), rec))
            .collect();
        let avail_call_ids: BTreeSet<String> = call_index
            .keys()
            .map(|call_id: &&str| (*call_id).to_string())
            .collect();
        let expanded_reasonings_init: BTreeSet<String> = expanded_reasonings_sig.get_untracked();
        if messages.is_empty() && !streaming_sig.get() {
            if let Ok(mut cache) = msg_subtree_cache.try_borrow_mut() {
                cache.clear();
            }
            let prefs: UserPreferences = prefs_sig.get();
            let store: ModelConfigStore = store_sig.get();
            let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
            let (welcome_scope, welcome_node): (Scope, NodeId) = ReactiveRuntime::untracked(|| {
                Scope::run(|_: Scope| {
                    mount_editorial_welcome_stage(
                        &st_stream, &store, &snaps, &prefs, is_compact, live_tok,
                    )
                })
            });
            Context::current().get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(welcome_node, welcome_scope);
                },
                (),
            );
            mark_chat_nodes_theme_owned(&[welcome_node]);
            return vec![welcome_node];
        }
        let (output_level, show_msg_tokens): (ChatOutputLevel, bool) = stream_display_memo.get();
        let show_reasoning: bool = output_level.shows_reasoning();
        let show_calls: bool = output_level.shows_tool_calls();
        let window_limit: usize = visible_window_sig.get().max(1);
        let total_msgs: usize = messages.len();
        let start_idx: usize = total_msgs.saturating_sub(window_limit);
        let visible_slice: &[ChatMessageData] = &messages[start_idx..];
        let mut nodes: Vec<NodeId> = Vec::with_capacity(visible_slice.len().saturating_mul(2) + 2);
        if start_idx > 0 {
            let (earlier_scope, earlier_node): (Scope, NodeId) = ReactiveRuntime::untracked(|| {
                Scope::run(|_: Scope| {
                    mount_load_earlier_messages_btn(
                        start_idx,
                        is_compact,
                        visible_window_sig,
                        st_stream.active_locale_untracked(),
                        live_tok,
                    )
                })
            });
            Context::current().get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(earlier_node, earlier_scope);
                },
                (),
            );
            nodes.push(earlier_node);
        }
        let theme_key_now: ThemeKey = live_tok.key();
        let mut calls_by_msg: HashMap<&str, Vec<&AgentCallRecord>> =
            HashMap::with_capacity(visible_slice.len());
        if show_calls {
            for rec in all_calls.iter() {
                calls_by_msg
                    .entry(rec.get_message_id().as_str())
                    .or_default()
                    .push(rec);
            }
        }
        let scene_cache_chk: SceneHandle = Context::current().get_scene().clone();
        let mut prev_cache: HashMap<String, (u64, Vec<NodeId>)> = msg_subtree_cache
            .try_borrow_mut()
            .map(|mut cache: RefMut<'_, HashMap<String, (u64, Vec<NodeId>)>>| take(&mut *cache))
            .unwrap_or_default();
        let mut next_cache: HashMap<String, (u64, Vec<NodeId>)> =
            HashMap::with_capacity(visible_slice.len());
        for msg in visible_slice.iter() {
            let msg_calls: &[&AgentCallRecord] = calls_by_msg
                .get(msg.get_id().as_str())
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let msg_fp: u64 = compute_chat_message_render_fingerprint(
                msg,
                blocks_map.get(msg.get_id()),
                reasonings_map.get(msg.get_id()),
                timelines_map.get(msg.get_id()),
                msg_calls,
                (show_reasoning, show_calls, show_msg_tokens, is_compact),
                theme_key_now,
            );
            if let Some((cached_fp, cached_nodes)) = prev_cache.remove(msg.get_id())
                && !cached_nodes.is_empty()
                && scene_cache_chk.with_read(
                    |tree: &SceneTree| {
                        let all_alive: bool = cached_nodes
                            .iter()
                            .all(|nid: &NodeId| tree.get_node(*nid).is_some());
                        all_alive
                            && (cached_fp == msg_fp
                                || tree_has_visible_fullscreen_portal_in_subtrees(
                                    tree,
                                    &cached_nodes,
                                ))
                    },
                    false,
                )
            {
                nodes.extend(cached_nodes.iter().copied());
                let _: Option<(u64, Vec<NodeId>)> =
                    next_cache.insert(msg.get_id().clone(), (cached_fp, cached_nodes));
                continue;
            }
            let (msg_scope, msg_nodes): (Scope, Vec<NodeId>) = ReactiveRuntime::untracked(|| {
                Scope::run(|_: Scope| {
                    let mut built: Vec<NodeId> = Vec::new();
                    if let Some(timeline) = timelines_map.get(msg.get_id())
                        && !timeline.is_empty()
                    {
                        let inline_blocks_opt: Option<&Vec<DynamicUiBlock>> =
                            blocks_map.get(msg.get_id());
                        let first_text_idx: Option<usize> = timeline.iter().position(|seg: &ChatTimelineSegment| {
                        matches!(seg, ChatTimelineSegment::Text { markdown } if !markdown.trim().is_empty())
                    });
                        let render_units: Vec<ChatTimelineRenderUnit> = group_timeline_call_bursts(
                            msg.get_id(),
                            timeline,
                            &avail_call_ids,
                            show_calls,
                            show_reasoning,
                        );
                        let mut rendered_call_ids: BTreeSet<&str> = BTreeSet::new();
                        let mut rendered_block_indices: BTreeSet<usize> = BTreeSet::new();
                        for unit in render_units.into_iter() {
                            match unit {
                                ChatTimelineRenderUnit::Segment(seg_idx) => {
                                    let Some(seg) = timeline.get(seg_idx) else {
                                        continue;
                                    };
                                    match seg {
                                        ChatTimelineSegment::Reasoning { text } => {
                                            if show_reasoning && !text.trim().is_empty() {
                                                let toggle_key: String =
                                                    format!("{}:r:{seg_idx}", msg.get_id());
                                                let is_r_exp: bool =
                                                    expanded_reasonings_init.contains(&toggle_key);
                                                built.push(mount_reasoning_card(
                                                    Signal::new(text.clone()),
                                                    false,
                                                    is_r_exp,
                                                    Some((toggle_key, expanded_reasonings_sig)),
                                                    &st_stream,
                                                    live_tok,
                                                    None,
                                                ));
                                            }
                                        }
                                        ChatTimelineSegment::Text { markdown } => {
                                            if !markdown.trim().is_empty() {
                                                if Some(seg_idx) == first_text_idx {
                                                    built.push(mount_primary_chat_message_bubble(
                                                        msg,
                                                        markdown,
                                                        show_msg_tokens,
                                                        is_compact,
                                                        &st_stream,
                                                        live_tok,
                                                    ));
                                                } else {
                                                    built.push(mount_timeline_continuation_bubble(
                                                        markdown, false, &st_stream, live_tok,
                                                    ));
                                                }
                                            }
                                        }
                                        ChatTimelineSegment::DynamicBlock { block_index } => {
                                            if let Some(list) = inline_blocks_opt
                                                && let Some(block) = list.get(*block_index)
                                                && rendered_block_indices.insert(*block_index)
                                                && !matches!(
                                                    block,
                                                    DynamicUiBlock::ApprovalGate { .. }
                                                )
                                            {
                                                built.push(view! {
                                                    DynamicUiBlockView {
                                                        block: block.clone()
                                                        state: st_stream.clone()
                                                        tokens: live_tok
                                                    }
                                                });
                                            }
                                        }
                                        ChatTimelineSegment::Call { .. } => {}
                                    }
                                }
                                ChatTimelineRenderUnit::SingleCall(call_id) => {
                                    if let Some(rec) = call_index.get(call_id.as_str()).copied()
                                        && rendered_call_ids.insert(rec.get_id().as_str())
                                    {
                                        built.push(mount_call_record_card(
                                            rec, &st_stream, live_tok,
                                        ));
                                    }
                                }
                                ChatTimelineRenderUnit::CallBurst { group_id, call_ids } => {
                                    let mut burst_recs: Vec<&AgentCallRecord> =
                                        Vec::with_capacity(call_ids.len());
                                    for cid in call_ids.iter() {
                                        if let Some(rec) = call_index.get(cid.as_str()).copied()
                                            && rendered_call_ids.insert(rec.get_id().as_str())
                                        {
                                            burst_recs.push(rec);
                                        }
                                    }
                                    if burst_recs.len() >= 2 {
                                        built.push(mount_call_burst_drawer(
                                            &group_id,
                                            &burst_recs,
                                            false,
                                            &st_stream,
                                            live_tok,
                                        ));
                                    } else if let Some(rec) = burst_recs.into_iter().next() {
                                        built.push(mount_call_record_card(
                                            rec, &st_stream, live_tok,
                                        ));
                                    }
                                }
                            }
                        }
                        if show_calls {
                            let mut trailing_ids: Vec<String> = Vec::new();
                            for rec in all_calls.iter() {
                                if rec.get_message_id() == msg.get_id()
                                    && rendered_call_ids.insert(rec.get_id().as_str())
                                {
                                    trailing_ids.push(rec.get_id().clone());
                                }
                            }
                            if let Some(tail_unit) =
                                group_trailing_call_burst(msg.get_id(), trailing_ids)
                            {
                                match tail_unit {
                                    ChatTimelineRenderUnit::SingleCall(cid) => {
                                        if let Some(rec) = call_index.get(cid.as_str()).copied() {
                                            built.push(mount_call_record_card(
                                                rec, &st_stream, live_tok,
                                            ));
                                        }
                                    }
                                    ChatTimelineRenderUnit::CallBurst { group_id, call_ids } => {
                                        let mut burst_recs: Vec<&AgentCallRecord> =
                                            Vec::with_capacity(call_ids.len());
                                        for cid in call_ids.iter() {
                                            if let Some(rec) = call_index.get(cid.as_str()).copied()
                                            {
                                                burst_recs.push(rec);
                                            }
                                        }
                                        built.push(mount_call_burst_drawer(
                                            &group_id,
                                            &burst_recs,
                                            false,
                                            &st_stream,
                                            live_tok,
                                        ));
                                    }
                                    ChatTimelineRenderUnit::Segment(_) => {}
                                }
                            }
                        }
                        if let Some(inline_blocks) = inline_blocks_opt {
                            for (blk_idx, block) in inline_blocks.iter().enumerate() {
                                if rendered_block_indices.insert(blk_idx)
                                    && !matches!(block, DynamicUiBlock::ApprovalGate { .. })
                                {
                                    built.push(view! {
                                        DynamicUiBlockView {
                                            block: block.clone()
                                            state: st_stream.clone()
                                            tokens: live_tok
                                        }
                                    });
                                }
                            }
                        }
                        return built;
                    }
                    if show_reasoning
                        && let Some(reasoning_text) = reasonings_map.get(msg.get_id())
                        && !reasoning_text.trim().is_empty()
                    {
                        let is_r_exp: bool = expanded_reasonings_init.contains(msg.get_id());
                        let mid_toggle: String = msg.get_id().clone();
                        built.push(mount_reasoning_card(
                            Signal::new(reasoning_text.clone()),
                            false,
                            is_r_exp,
                            Some((mid_toggle, expanded_reasonings_sig)),
                            &st_stream,
                            live_tok,
                            None,
                        ));
                    }
                    if show_calls {
                        let msg_recs: Vec<&AgentCallRecord> = all_calls
                            .iter()
                            .filter(|rec: &&AgentCallRecord| rec.get_message_id() == msg.get_id())
                            .collect();
                        if msg_recs.len() >= 2 {
                            let group_id: String = format!("{}:burst:legacy", msg.get_id());
                            built.push(mount_call_burst_drawer(
                                &group_id, &msg_recs, false, &st_stream, live_tok,
                            ));
                        } else if let Some(rec) = msg_recs.into_iter().next() {
                            built.push(mount_call_record_card(rec, &st_stream, live_tok));
                        }
                    }
                    let should_mount_bubble: bool = msg.get_role() != ChatRole::Assistant
                        || !msg.get_content().trim().is_empty();
                    if should_mount_bubble {
                        built.push(mount_primary_chat_message_bubble(
                            msg,
                            msg.get_content(),
                            show_msg_tokens,
                            is_compact,
                            &st_stream,
                            live_tok,
                        ));
                    }
                    if let Some(inline_blocks) = blocks_map.get(msg.get_id()) {
                        for block in inline_blocks.iter() {
                            if !matches!(block, DynamicUiBlock::ApprovalGate { .. }) {
                                built.push(view! {
                                    DynamicUiBlockView {
                                        block: block.clone()
                                        state: st_stream.clone()
                                        tokens: live_tok
                                    }
                                });
                            }
                        }
                    }
                    built
                })
            });
            if let Some(&first_node) = msg_nodes.first() {
                scene_cache_chk.with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(first_node, msg_scope);
                    },
                    (),
                );
                mark_chat_nodes_theme_owned(&msg_nodes);
                nodes.extend(msg_nodes.iter().copied());
                let _: Option<(u64, Vec<NodeId>)> =
                    next_cache.insert(msg.get_id().clone(), (msg_fp, msg_nodes));
            } else {
                msg_scope.dispose();
            }
        }
        if let Ok(mut cache) = msg_subtree_cache.try_borrow_mut() {
            *cache = next_cache;
        }
        nodes
    };
    let (init_lane_pad, init_msg_gap, _): (f32, f32, f32) =
        chat_density_metrics(init_prefs.get_density(), is_compact);
    let insp_chip_pad_x: f32 = if is_compact {
        CHAT_TOOLBAR_CHIP_PAD_X_COMPACT_PX
    } else {
        CHAT_TOOLBAR_CHIP_PAD_X_PX
    };
    let st_remote_bar: AgentClientState = state.clone();
    let build_remote_target_chrome = move || -> Vec<NodeId> {
        let active_target: ThreadExecutionTarget = active_target_sig.get();
        let ThreadExecutionTarget::RemotePc {
            ref pc_id,
            ref pc_name,
        } = active_target
        else {
            return Vec::new();
        };
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let paired_pcs_snap: Vec<PairedPcProfile> = paired_pcs_sig.get();
        let peer_health_snap: BTreeMap<String, bool> = st_remote_bar.get_remote_peer_health().get();
        let reconn_set_snap: BTreeSet<String> = st_remote_bar.get_reconnecting_remote_pcs().get();
        let model_source_snap: ThreadModelSource =
            st_remote_bar.get_active_thread_model_source().get();
        let remote_entries_snap: Vec<RemoteModelCatalogEntry> =
            st_remote_bar.get_remote_model_catalog_entries().get();
        let _local_store_snap: ModelConfigStore = st_remote_bar.get_model_store().get();
        let _local_tid_model: String = st_remote_bar.get_active_thread_model_profile_id().get();
        let is_reconnecting: bool = reconn_set_snap.contains(pc_id.as_str());
        let is_offline: bool = peer_health_snap.get(pc_id.as_str()).copied() == Some(false);
        let cur_loc: AppLocale = locale_sig.get();
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let remote_model: String = st_remote_bar.format_remote_thread_model_label(
            pc_id.as_str(),
            cur_loc,
            &model_source_snap,
            &remote_entries_snap,
            &paired_pcs_snap,
        );
        let prefix_lbl: &str = t(cur_loc, I18N_KEY_CHAT_REMOTE_BAR_PREFIX);
        let isolated_lbl: &str = t(cur_loc, I18N_KEY_CHAT_REMOTE_BAR_ISOLATED);
        let return_lbl: String = t(cur_loc, I18N_KEY_CHAT_REMOTE_RETURN_LOCAL).to_string();
        let offline_lbl: &str = t(cur_loc, I18N_KEY_CHAT_REMOTE_OFFLINE);
        let banner_text: String = if is_offline {
            format!("{prefix_lbl}: {pc_name} · {offline_lbl}")
        } else {
            format!("{prefix_lbl}: {pc_name} · {isolated_lbl}")
        };
        let accent_c: Color = if is_offline {
            lp.get_destructive()
        } else {
            lp.get_primary()
        };
        let bar_bg: Color = ThemeTokens::blend_over(accent_c.with_alpha(22), lp.get_card());
        let bar_fg: Color = lp.readable_foreground_with(lp.get_foreground(), bar_bg);
        let bar_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::new(6.0, SPACE_SM, 6.0, SPACE_SM))
            Paint::Background(bar_bg)
            Paint::Border(Border::new(lg.get_border_width(), accent_c.with_alpha(110)))
            Paint::Radius(Length::Number(lg.get_radius_md()))
            Flex::Shrink(FlexFactor::None)
        };
        let left_grp_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
        };
        let right_actions_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
        };
        let bar_txt_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(bar_fg)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let st_return: AgentClientState = st_remote_bar.clone();
        let return_btn_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Shrink(FlexFactor::None)
        };
        let return_btn: NodeId = view! {
            EuvButton {
                label: return_lbl
                tokens: live_tok
                outline()
                small()
                style: return_btn_style
                on_click: move |_: &Event| {
                    st_return.return_to_local_thread();
                }
            }
        };
        let action_cluster: NodeId = if is_offline {
            let st_reconn: AgentClientState = st_remote_bar.clone();
            let reconn_pc_id: String = pc_id.clone();
            let reconn_label: String = if is_reconnecting {
                PEER_STATUS_CONNECTING.to_string()
            } else {
                t(cur_loc, I18N_KEY_CHAT_REMOTE_RECONNECT).to_string()
            };
            let reconn_btn: NodeId = view! {
                EuvButton {
                    label: reconn_label
                    tokens: live_tok
                    outline()
                    small()
                    disabled: is_reconnecting
                    style: return_btn_style
                    on_click: move |_: &Event| {
                        if !is_reconnecting {
                            st_reconn.probe_remote_peer_health(&reconn_pc_id);
                        }
                    }
                }
            };
            view! {
                row {
                    style: right_actions_style
                    { reconn_btn }
                    { return_btn }
                }
            }
        } else {
            view! {
                row {
                    style: right_actions_style
                    { return_btn }
                }
            }
        };
        let remote_pill: NodeId =
            mount_remote_pc_strip_badge(pc_name, insp_chip_pad_x, live_tok, &st_remote_bar);
        let remote_bar: NodeId = if !remote_model.is_empty() {
            let model_badge: NodeId = view! {
                EuvBadge {
                    label: remote_model
                    tone: if is_offline { EuvTone::Destructive } else { EuvTone::Primary }
                    tokens: live_tok
                }
            };
            view! {
                row {
                    style: bar_style
                    row {
                        style: left_grp_style
                        text {
                            style: bar_txt_style
                            { banner_text }
                        }
                        { model_badge }
                        { remote_pill }
                    }
                    { action_cluster }
                }
            }
        } else {
            view! {
                row {
                    style: bar_style
                    row {
                        style: left_grp_style
                        text {
                            style: bar_txt_style
                            { banner_text }
                        }
                        { remote_pill }
                    }
                    { action_cluster }
                }
            }
        };
        mark_chat_nodes_theme_owned(&[remote_bar]);
        vec![remote_bar]
    };
    let remote_bar_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let remote_bar_host: NodeId = view! {
        column {
            style: remote_bar_host_style
            bind_children: build_remote_target_chrome
        }
    };
    let vp_sig_chat: Signal<Size> = EuvHooks::use_viewport_size();
    let init_vp_chat: Size = vp_sig_chat.get_untracked();
    let init_vp_mode_chat: WorkspaceViewportMode =
        AgentClientState::classify_viewport(init_vp_chat.get_width());
    let init_hdr_hidden: bool = chrome_hidden_sig.get_untracked()
        && state.active_device_platform().is_mobile()
        && init_prefs.get_auto_hide_chrome_on_scroll();
    let chat_host_platform: PlatformKind = Context::current().get_platform();
    let (init_hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry_for_platform(
            init_vp_chat,
            init_safe,
            init_vp_mode_chat,
            init_hdr_hidden,
            chat_host_platform,
        );
    let rendered_inspector_tab_sig: Signal<Option<ChatInspectorTab>> =
        Signal::new(inspector_tab_sig.get_untracked());
    let inspector_snaps_sig: Signal<Vec<SessionSnapshotSummary>> =
        state.get_active_thread_snapshots();
    let st_popover: AgentClientState = state.clone();
    let build_detached_inspector_popover = move || -> Vec<NodeId> {
        let Some(tab) = rendered_inspector_tab_sig.get() else {
            return Vec::new();
        };
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lg: ThemeGeometry = live_tok.get_geometry();
        let _cur_loc: AppLocale = locale_sig.get();
        let (skills, mcps, topology_graph): (
            Vec<LoadedSkillSummary>,
            Vec<LoadedMcpSummary>,
            AgentCallTopologyGraph,
        ) = match tab {
            ChatInspectorTab::Skills => {
                let _prog: ProgressiveContextState = prog_sig.get();
                let _snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
                (
                    st_popover.loaded_skill_summaries(),
                    Vec::new(),
                    AgentCallTopologyGraph::default(),
                )
            }
            ChatInspectorTab::Mcp => {
                let _prog: ProgressiveContextState = prog_sig.get();
                let _snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
                (
                    Vec::new(),
                    st_popover.loaded_mcp_summaries(),
                    AgentCallTopologyGraph::default(),
                )
            }
            ChatInspectorTab::Calls => (Vec::new(), Vec::new(), AgentCallTopologyGraph::default()),
            ChatInspectorTab::Charter => {
                let _charter: TaskCharter = charter_sig.get();
                let _metrics: CoordinationMetrics = coord_metrics_sig.get();
                let _bb: CoordinationBlackboardSnapshot = blackboard_sig.get();
                let _thresh_pct: u8 = prefs_sig
                    .with(|p: &UserPreferences| p.get_auto_compact_threshold_pct())
                    .unwrap_or(DEFAULT_AUTO_COMPACT_THRESHOLD_PCT);
                (Vec::new(), Vec::new(), AgentCallTopologyGraph::default())
            }
            ChatInspectorTab::Topology => {
                let init_graph: AgentCallTopologyGraph = ReactiveRuntime::untracked(|| {
                    build_session_call_topology_for_state(&st_popover)
                });
                (Vec::new(), Vec::new(), init_graph)
            }
            ChatInspectorTab::Snapshots => {
                let _snap_len: usize = inspector_snaps_sig
                    .with(|items: &Vec<SessionSnapshotSummary>| items.len())
                    .unwrap_or(0);
                (Vec::new(), Vec::new(), AgentCallTopologyGraph::default())
            }
        };
        let drawer: NodeId = mount_chat_inspector_drawer_inner(
            tab,
            &st_popover,
            &skills,
            &mcps,
            &topology_graph,
            is_compact,
            live_tok,
        );
        let pop_card_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Number(0.0))
            Height::Max(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Paint::Background(COLOR_TRANSPARENT)
            Paint::Radius(Length::Number(lg.get_radius_lg()))
            Flex::Shrink(FlexFactor::One)
        };
        let pop_card: NodeId = view! {
            column {
                style: pop_card_style
                { drawer }
            }
        };
        mark_chat_nodes_theme_owned(&[pop_card]);
        vec![pop_card]
    };
    let init_popover_open: bool = inspector_tab_sig.get_untracked().is_some();
    let init_popover_max_h: f32 =
        AgentSafeSync::clamp_f32(init_vp_chat.get_height() * 0.52, 180.0, 460.0);
    let inspector_popover_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Max(Length::Number(init_popover_max_h))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::new(0.0, init_lane_pad, 4.0, init_lane_pad))
        Layout::Overflow(Overflow::Hidden)
        Interact::StopScroll(Toggle::On)
        Flex::Shrink(FlexFactor::None)
        if init_popover_open { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
        if init_popover_open { Interact::PointerEvents(PointerEvents::Auto) } else { Interact::PointerEvents(PointerEvents::None) }
    };
    let chat_init_loc: AppLocale = state.active_locale_untracked();
    let inspector_popover_host: NodeId = view! {
        column {
            style: inspector_popover_style
            role: A11yRole::Group
            a11y_label: t(chat_init_loc, I18N_KEY_CHAT_A11Y_DETACHED_POPOVER).to_string()
            bind_children: build_detached_inspector_popover
        }
    };
    let init_has_remote_bar: bool = matches!(
        active_target_sig.get_untracked(),
        ThreadExecutionTarget::RemotePc { .. }
    );
    let inspector_strip_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(
            CHAT_INSPECTOR_STRIP_PAD_TOP_PX,
            init_lane_pad,
            CHAT_INSPECTOR_STRIP_PAD_BOTTOM_PX,
            init_lane_pad,
        ))
        Paint::Background(pal.get_background().with_alpha(238))
        Flex::Shrink(FlexFactor::None)
        if init_has_remote_bar { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
        if init_has_remote_bar { Interact::PointerEvents(PointerEvents::Auto) } else { Interact::PointerEvents(PointerEvents::None) }
    };
    let inspector_strip_host: NodeId = view! {
        column {
            style: inspector_strip_style
            { remote_bar_host }
        }
    };
    let init_inspector_top: f32 =
        (init_hdr_h - init_safe.get_top().max(0.0)).max(0.0) + 1.0 + CHAT_TOP_CHROME_GAP_PX;
    let inspector_host_style: Style = style! {
        Layout::Position(Position::Absolute)
        Space::Inset(Inset::new(Some(init_inspector_top), Some(0.0), None, Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(4.0))
        Paint::Background(COLOR_TRANSPARENT)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME + 2))
        Layout::Display(Display::None)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let inspector_host: NodeId = view! {
        portal {
            style: inspector_host_style
            { inspector_strip_host }
            { inspector_popover_host }
        }
    };
    let msg_list_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(init_msg_gap))
        Flex::Shrink(FlexFactor::None)
    };
    let messages_host: NodeId = view! {
        column {
            style: msg_list_style
        }
    };
    let ctx_msgs_host: Context = Context::current();
    let sc_msgs_host: SceneHandle = ctx_msgs_host.get_scene().clone();
    let (msgs_host_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_children: Vec<NodeId> =
                Context::with(ctx_msgs_host.clone(), &build_message_stream);
            park_fullscreen_subtrees_from_host(
                &sc_msgs_host,
                messages_host,
                fs_parking_host,
                &next_children,
            );
            sc_msgs_host.replace_children_safe(messages_host, next_children);
        })
    });
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(messages_host, msgs_host_scope);
        },
        (),
    );
    let seg_text_signals: StreamingSegmentTextMap = Rc::new(RefCell::new(BTreeMap::new()));
    let seg_tail_signals: StreamingSegmentBoolMap = Rc::new(RefCell::new(BTreeMap::new()));
    let live_stream_struct_sig: Signal<Vec<String>> = Signal::new(Vec::new());
    let seg_text_for_sync: StreamingSegmentTextMap = Rc::clone(&seg_text_signals);
    let seg_tail_for_sync: StreamingSegmentBoolMap = Rc::clone(&seg_tail_signals);
    let live_scrolls_for_sync: ReasoningScrollMap = Rc::clone(&live_reasoning_scrolls);
    let (streaming_sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let is_live: bool = streaming_sig.get();
            if !is_live {
                if let Ok(mut text_map) = seg_text_for_sync.try_borrow_mut() {
                    text_map.clear();
                }
                if let Ok(mut tail_map) = seg_tail_for_sync.try_borrow_mut() {
                    tail_map.clear();
                }
                if let Ok(mut scroll_map) = live_scrolls_for_sync.try_borrow_mut() {
                    scroll_map.clear();
                }
                let _: bool = live_stream_struct_sig.set_if_changed(Vec::new());
                return;
            }
            let output_level: ChatOutputLevel =
                prefs_sig.with_ref(|p: &UserPreferences| p.get_output_level());
            let mut pending_text_updates: Vec<(Signal<String>, String)> = Vec::new();
            let mut pending_tail_updates: Vec<(Signal<bool>, bool)> = Vec::new();
            let mut pending_new_text: Vec<(usize, String)> = Vec::new();
            let mut pending_new_tail: Vec<(usize, bool)> = Vec::new();
            let timeline_empty: bool = stream_timeline_sig.with_ref(Vec::is_empty);
            let (has_flat_text, has_flat_reasoning): (bool, bool) = if timeline_empty {
                (
                    stream_content_sig.with_ref(|txt: &String| !txt.trim().is_empty()),
                    stream_reasoning_sig.with_ref(|txt: &String| !txt.trim().is_empty()),
                )
            } else {
                (false, false)
            };
            let next_struct: Vec<String> = stream_timeline_sig.with_ref(
                |timeline: &Vec<ChatTimelineSegment>| -> Vec<String> {
                    if !timeline.is_empty()
                        && let (Ok(text_map), Ok(tail_map)) = (
                            seg_text_for_sync.try_borrow(),
                            seg_tail_for_sync.try_borrow(),
                        )
                    {
                        let total_segs: usize = timeline.len();
                        for (seg_idx, seg) in timeline.iter().enumerate() {
                            let is_tail: bool = seg_idx + 1 == total_segs;
                            match seg {
                                ChatTimelineSegment::Text { markdown } => {
                                    match text_map.get(&seg_idx) {
                                        Some(txt_sig) => {
                                            let text_changed: bool = txt_sig
                                                .try_with_ref_untracked(|cur: &String| {
                                                    cur.as_str() != markdown.as_str()
                                                })
                                                .unwrap_or(true);
                                            if text_changed {
                                                pending_text_updates
                                                    .push((*txt_sig, markdown.clone()));
                                            }
                                        }
                                        None => {
                                            pending_new_text.push((seg_idx, markdown.clone()));
                                        }
                                    }
                                    match tail_map.get(&seg_idx) {
                                        Some(tail_sig) => {
                                            let tail_changed: bool = tail_sig
                                                .try_with_ref_untracked(|cur: &bool| {
                                                    *cur != is_tail
                                                })
                                                .unwrap_or(true);
                                            if tail_changed {
                                                pending_tail_updates.push((*tail_sig, is_tail));
                                            }
                                        }
                                        None => pending_new_tail.push((seg_idx, is_tail)),
                                    }
                                }
                                ChatTimelineSegment::Reasoning { text } => {
                                    match text_map.get(&seg_idx) {
                                        Some(txt_sig) => {
                                            let text_changed: bool = txt_sig
                                                .try_with_ref_untracked(|cur: &String| {
                                                    cur.as_str() != text.as_str()
                                                })
                                                .unwrap_or(true);
                                            if text_changed {
                                                pending_text_updates.push((*txt_sig, text.clone()));
                                            }
                                        }
                                        None => pending_new_text.push((seg_idx, text.clone())),
                                    }
                                }
                                ChatTimelineSegment::Call { .. }
                                | ChatTimelineSegment::DynamicBlock { .. } => {}
                            }
                        }
                    }
                    stream_calls_sig.with_ref(
                        |streaming_calls: &Vec<AgentCallRecord>| -> Vec<String> {
                            call_records_sig.with_ref(
                                |all_calls: &Vec<AgentCallRecord>| -> Vec<String> {
                                    stream_dyn_blocks_sig.with_ref(
                                        |dyn_blocks: &Vec<DynamicUiBlock>| -> Vec<String> {
                                            let mut live_calls: Vec<&AgentCallRecord> =
                                                if streaming_calls.is_empty()
                                                    && all_calls.is_empty()
                                                {
                                                    Vec::new()
                                                } else {
                                                    Vec::with_capacity(streaming_calls.len() + 4)
                                                };
                                            let mut seen_ids: BTreeSet<&str> = BTreeSet::new();
                                            for rec in streaming_calls.iter() {
                                                if seen_ids.insert(rec.get_id().as_str()) {
                                                    live_calls.push(rec);
                                                }
                                            }
                                            for rec in all_calls.iter() {
                                                if rec.get_message_id().is_empty()
                                                    && seen_ids.insert(rec.get_id().as_str())
                                                {
                                                    live_calls.push(rec);
                                                }
                                            }
                                            compute_streaming_slot_structure(
                                                true,
                                                output_level,
                                                timeline,
                                                has_flat_text,
                                                has_flat_reasoning,
                                                &live_calls,
                                                dyn_blocks,
                                            )
                                        },
                                    )
                                },
                            )
                        },
                    )
                },
            );
            if !pending_new_text.is_empty()
                && let Ok(mut text_map) = seg_text_for_sync.try_borrow_mut()
            {
                for (seg_idx, initial) in pending_new_text.into_iter() {
                    let _: Option<Signal<String>> = text_map.insert(seg_idx, Signal::new(initial));
                }
            }
            if !pending_new_tail.is_empty()
                && let Ok(mut tail_map) = seg_tail_for_sync.try_borrow_mut()
            {
                for (seg_idx, initial) in pending_new_tail.into_iter() {
                    let _: Option<Signal<bool>> = tail_map.insert(seg_idx, Signal::new(initial));
                }
            }
            for (sig, val) in pending_text_updates.into_iter() {
                let _: bool = sig.set_if_changed(val);
            }
            for (sig, val) in pending_tail_updates.into_iter() {
                let _: bool = sig.set_if_changed(val);
            }
            let _: bool = live_stream_struct_sig.set_if_changed(next_struct);
        })
    });
    let st_live_copy: AgentClientState = state.clone();
    let live_reasoning_scrolls_slot: ReasoningScrollMap = Rc::clone(&live_reasoning_scrolls);
    let seg_text_for_slot: StreamingSegmentTextMap = Rc::clone(&seg_text_signals);
    let seg_tail_for_slot: StreamingSegmentBoolMap = Rc::clone(&seg_tail_signals);
    let build_streaming_slot = move || -> Vec<NodeId> {
        let struct_keys: Vec<String> = live_stream_struct_sig.get();
        if struct_keys.is_empty() || !streaming_sig.get_untracked() {
            return Vec::new();
        }
        if let Ok(mut map) = live_reasoning_scrolls_slot.try_borrow_mut() {
            let cur_scene: SceneHandle = Context::current().get_scene().clone();
            cur_scene.with_read(
                |tree: &SceneTree| {
                    for (nid, saved_pt) in map.values_mut() {
                        if let Some(node) = tree.get_node(*nid) {
                            *saved_pt = node.get_layout_box().get_scroll_offset();
                        }
                    }
                },
                (),
            );
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_loc: AppLocale = locale_sig.get();
        let output_level: ChatOutputLevel = prefs_sig.get_untracked().get_output_level();
        let show_reasoning: bool = output_level.shows_reasoning();
        let show_calls: bool = output_level.shows_tool_calls();
        let author: String = stream_author_sig.get_untracked();
        let live_reasoning_toggled: BTreeSet<String> = live_reasoning_toggled_sig.get_untracked();
        let streaming_calls: Vec<AgentCallRecord> = stream_calls_sig.get_untracked();
        let streaming_dyn_blocks: Vec<DynamicUiBlock> = stream_dyn_blocks_sig.get_untracked();
        let streaming_timeline: Vec<ChatTimelineSegment> = stream_timeline_sig.get_untracked();
        let all_calls: Vec<AgentCallRecord> = call_records_sig.get_untracked();
        let mut live_calls: Vec<&AgentCallRecord> = Vec::with_capacity(streaming_calls.len() + 4);
        let mut seen_call_ids: BTreeSet<&str> = BTreeSet::new();
        for rec in streaming_calls.iter() {
            if seen_call_ids.insert(rec.get_id().as_str()) {
                live_calls.push(rec);
            }
        }
        for rec in all_calls.iter() {
            if rec.get_message_id().is_empty() && seen_call_ids.insert(rec.get_id().as_str()) {
                live_calls.push(rec);
            }
        }
        if !streaming_timeline.is_empty() {
            let first_text_idx: Option<usize> = streaming_timeline.iter().position(|seg: &ChatTimelineSegment| {
                matches!(seg, ChatTimelineSegment::Text { markdown } if !markdown.trim().is_empty())
            });
            let avail_live_ids: BTreeSet<String> = live_calls
                .iter()
                .copied()
                .map(|r: &AgentCallRecord| r.get_id().clone())
                .collect();
            let live_units: Vec<ChatTimelineRenderUnit> = group_timeline_call_bursts(
                CHAT_LIVE_BURST_PREFIX,
                &streaming_timeline,
                &avail_live_ids,
                show_calls,
                show_reasoning,
            );
            let mut nodes: Vec<NodeId> = Vec::with_capacity(streaming_timeline.len() + 2);
            let mut rendered_call_ids: BTreeSet<&str> = BTreeSet::new();
            let mut rendered_block_indices: BTreeSet<usize> = BTreeSet::new();
            let total_segs: usize = streaming_timeline.len();
            for unit in live_units.into_iter() {
                match unit {
                    ChatTimelineRenderUnit::Segment(seg_idx) => {
                        let Some(seg) = streaming_timeline.get(seg_idx) else {
                            continue;
                        };
                        let is_active_tail: bool = seg_idx + 1 == total_segs;
                        match seg {
                            ChatTimelineSegment::Reasoning { text } => {
                                if show_reasoning && !text.trim().is_empty() {
                                    let toggle_key: String =
                                        format!("{CHAT_TIMELINE_LIVE_REASONING_PREFIX}{seg_idx}");
                                    let scroll_key: String = toggle_key.clone();
                                    let toggled: bool =
                                        live_reasoning_toggled.contains(&toggle_key);
                                    let is_expanded: bool =
                                        if is_active_tail { !toggled } else { toggled };
                                    let seg_sig: Signal<String> =
                                        match seg_text_for_slot.try_borrow_mut() {
                                            Ok(mut map) => *map
                                                .entry(seg_idx)
                                                .or_insert_with(|| Signal::new(text.clone())),
                                            Err(_) => Signal::new(text.clone()),
                                        };
                                    nodes.push(mount_reasoning_card(
                                        seg_sig,
                                        is_active_tail,
                                        is_expanded,
                                        Some((toggle_key, live_reasoning_toggled_sig)),
                                        &st_live_copy,
                                        live_tok,
                                        Some((scroll_key, Rc::clone(&live_reasoning_scrolls_slot))),
                                    ));
                                }
                            }
                            ChatTimelineSegment::Text { markdown } => {
                                if !markdown.trim().is_empty() {
                                    let seg_content_sig: Signal<String> =
                                        match seg_text_for_slot.try_borrow_mut() {
                                            Ok(mut map) => *map
                                                .entry(seg_idx)
                                                .or_insert_with(|| Signal::new(markdown.clone())),
                                            Err(_) => Signal::new(markdown.clone()),
                                        };
                                    let seg_streaming_sig: Signal<bool> =
                                        match seg_tail_for_slot.try_borrow_mut() {
                                            Ok(mut map) => *map
                                                .entry(seg_idx)
                                                .or_insert_with(|| Signal::new(is_active_tail)),
                                            Err(_) => Signal::new(is_active_tail),
                                        };
                                    if Some(seg_idx) == first_text_idx {
                                        let (prose_sig, openui_host): (Signal<String>, NodeId) =
                                            mount_streaming_openui_host(
                                                seg_content_sig,
                                                true,
                                                Some(fs_parking_host),
                                                &st_live_copy,
                                                live_tok,
                                            );
                                        let st_copy: AgentClientState = st_live_copy.clone();
                                        let live_item_style: Style = style! {
                                            Flex::Shrink(FlexFactor::None)
                                        };
                                        let live_msg: NodeId = view! {
                                            EuvChatMessage {
                                                role: ChatRole::Assistant
                                                content: prose_sig
                                                is_streaming: seg_streaming_sig
                                                tokens: live_tok
                                                message_id: CHAT_STREAMING_MSG_ID
                                                author: author.clone()
                                                timestamp: t(live_loc, I18N_KEY_CHAT_STREAMING_LIVE)
                                                code_blocks_collapsed_by_default: true
                                                full_width_bubble: true
                                                style: live_item_style
                                                on_copy: move |raw: &str| {
                                                    let copy_loc: AppLocale =
                                                    st_copy.active_locale_untracked();
                                                    handle_chat_copy_snippet(
                                                        &st_copy,
                                                        raw,
                                                        t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_MD),
                                                    );
                                                }
                                            }
                                        };
                                        align_chat_message_bubble_with_author(
                                            live_msg,
                                            ChatRole::Assistant,
                                        );
                                        attach_live_bubble_selection_sync(live_msg, prose_sig);
                                        nodes.push(live_msg);
                                        nodes.push(openui_host);
                                    } else {
                                        nodes.push(mount_timeline_continuation_bubble_reactive(
                                            seg_content_sig,
                                            seg_streaming_sig,
                                            Some(fs_parking_host),
                                            &st_live_copy,
                                            live_tok,
                                        ));
                                    }
                                }
                            }
                            ChatTimelineSegment::DynamicBlock { block_index } => {
                                if let Some(blk) = streaming_dyn_blocks.get(*block_index)
                                    && rendered_block_indices.insert(*block_index)
                                    && !matches!(blk, DynamicUiBlock::ApprovalGate { .. })
                                {
                                    nodes.push(view! {
                                        DynamicUiBlockView {
                                            block: blk.clone()
                                            state: st_live_copy.clone()
                                            tokens: live_tok
                                        }
                                    });
                                }
                            }
                            ChatTimelineSegment::Call { .. } => {}
                        }
                    }
                    ChatTimelineRenderUnit::SingleCall(call_id) => {
                        if let Some(rec) = live_calls
                            .iter()
                            .copied()
                            .find(|r: &&AgentCallRecord| r.get_id().as_str() == call_id.as_str())
                            && rendered_call_ids.insert(rec.get_id().as_str())
                        {
                            nodes.push(mount_call_record_card(rec, &st_live_copy, live_tok));
                        }
                    }
                    ChatTimelineRenderUnit::CallBurst { group_id, call_ids } => {
                        let mut burst_recs: Vec<&AgentCallRecord> =
                            Vec::with_capacity(call_ids.len());
                        for cid in call_ids.iter() {
                            if let Some(rec) = live_calls
                                .iter()
                                .copied()
                                .find(|r: &&AgentCallRecord| r.get_id().as_str() == cid.as_str())
                                && rendered_call_ids.insert(rec.get_id().as_str())
                            {
                                burst_recs.push(rec);
                            }
                        }
                        if burst_recs.len() >= 2 {
                            nodes.push(mount_call_burst_drawer(
                                &group_id,
                                &burst_recs,
                                true,
                                &st_live_copy,
                                live_tok,
                            ));
                        } else if let Some(rec) = burst_recs.into_iter().next() {
                            nodes.push(mount_call_record_card(rec, &st_live_copy, live_tok));
                        }
                    }
                }
            }
            if show_calls {
                let mut trailing_ids: Vec<String> = Vec::new();
                for rec in live_calls.iter() {
                    if rendered_call_ids.insert(rec.get_id().as_str()) {
                        trailing_ids.push(rec.get_id().clone());
                    }
                }
                if let Some(tail_unit) =
                    group_trailing_call_burst(CHAT_LIVE_BURST_PREFIX, trailing_ids)
                {
                    match tail_unit {
                        ChatTimelineRenderUnit::SingleCall(cid) => {
                            if let Some(rec) = live_calls
                                .iter()
                                .copied()
                                .find(|r: &&AgentCallRecord| r.get_id().as_str() == cid.as_str())
                            {
                                nodes.push(mount_call_record_card(rec, &st_live_copy, live_tok));
                            }
                        }
                        ChatTimelineRenderUnit::CallBurst { group_id, call_ids } => {
                            let mut burst_recs: Vec<&AgentCallRecord> =
                                Vec::with_capacity(call_ids.len());
                            for cid in call_ids.iter() {
                                if let Some(rec) =
                                    live_calls.iter().copied().find(|r: &&AgentCallRecord| {
                                        r.get_id().as_str() == cid.as_str()
                                    })
                                {
                                    burst_recs.push(rec);
                                }
                            }
                            nodes.push(mount_call_burst_drawer(
                                &group_id,
                                &burst_recs,
                                true,
                                &st_live_copy,
                                live_tok,
                            ));
                        }
                        ChatTimelineRenderUnit::Segment(_) => {}
                    }
                }
            }
            for (blk_idx, blk) in streaming_dyn_blocks.iter().enumerate() {
                if rendered_block_indices.insert(blk_idx)
                    && !matches!(blk, DynamicUiBlock::ApprovalGate { .. })
                {
                    nodes.push(view! {
                        DynamicUiBlockView {
                            block: blk.clone()
                            state: st_live_copy.clone()
                            tokens: live_tok
                        }
                    });
                }
            }
            if nodes.is_empty() {
                nodes.push(mount_streaming_working_indicator(live_loc, live_tok));
            }
            mark_chat_nodes_theme_owned(&nodes);
            return nodes;
        }
        let mut nodes: Vec<NodeId> =
            Vec::with_capacity(2 + live_calls.len() + streaming_dyn_blocks.len());
        let has_reasoning: bool =
            show_reasoning && !stream_reasoning_sig.get_untracked().trim().is_empty();
        if has_reasoning {
            nodes.push(mount_reasoning_card(
                stream_reasoning_sig,
                true,
                true,
                None,
                &st_live_copy,
                live_tok,
                Some((
                    CHAT_TIMELINE_LIVE_REASONING_PREFIX.to_string(),
                    Rc::clone(&live_reasoning_scrolls_slot),
                )),
            ));
        }
        if show_calls {
            if live_calls.len() >= 2 {
                let group_id: String = format!("{CHAT_LIVE_BURST_PREFIX}:burst:flat");
                nodes.push(mount_call_burst_drawer(
                    &group_id,
                    &live_calls,
                    true,
                    &st_live_copy,
                    live_tok,
                ));
            } else if let Some(rec) = live_calls.first().copied() {
                nodes.push(mount_call_record_card(rec, &st_live_copy, live_tok));
            }
        }
        for blk in streaming_dyn_blocks.iter() {
            if !matches!(blk, DynamicUiBlock::ApprovalGate { .. }) {
                nodes.push(view! {
                    DynamicUiBlockView {
                        block: blk.clone()
                        state: st_live_copy.clone()
                        tokens: live_tok
                    }
                });
            }
        }
        let rendered_any_calls: bool = show_calls && !live_calls.is_empty();
        let has_stream_text: bool =
            !sanitize_chat_message_for_display(stream_content_sig.get_untracked().as_str(), true)
                .trim()
                .is_empty();
        if has_stream_text {
            let clean_stream_sig: Signal<String> = Signal::new(sanitize_chat_message_for_display(
                stream_content_sig.get_untracked().as_str(),
                true,
            ));
            let (clean_stream_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let next_clean: String = stream_content_sig.with_ref(|raw: &String| {
                        sanitize_chat_message_for_display(raw.as_str(), true)
                    });
                    let _: bool = clean_stream_sig.set_if_changed(next_clean);
                })
            });
            let st_copy: AgentClientState = st_live_copy.clone();
            let live_item_style: Style = style! {
                Flex::Shrink(FlexFactor::None)
            };
            let live_msg: NodeId = view! {
                EuvChatMessage {
                    role: ChatRole::Assistant
                    content: clean_stream_sig
                    is_streaming: streaming_sig
                    tokens: live_tok
                    message_id: CHAT_STREAMING_MSG_ID
                    author: author
                    timestamp: t(live_loc, I18N_KEY_CHAT_STREAMING_LIVE)
                    code_blocks_collapsed_by_default: true
                    full_width_bubble: true
                    style: live_item_style
                    on_copy: move |raw: &str| {
                        let copy_loc: AppLocale = st_copy.active_locale_untracked();
                        handle_chat_copy_snippet(
                            &st_copy,
                            raw,
                            t(copy_loc, I18N_KEY_CHAT_LOG_COPIED_MD),
                        );
                    }
                }
            };
            align_chat_message_bubble_with_author(live_msg, ChatRole::Assistant);
            attach_live_bubble_selection_sync(live_msg, clean_stream_sig);
            Context::current().get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(live_msg, clean_stream_scope);
                },
                (),
            );
            nodes.push(live_msg);
        } else if !has_reasoning && !rendered_any_calls && streaming_dyn_blocks.is_empty() {
            nodes.push(mount_streaming_working_indicator(live_loc, live_tok));
        }
        mark_chat_nodes_theme_owned(&nodes);
        nodes
    };
    let streaming_host_style: Style = style! {
        Layout::Display(if streaming_sig.get_untracked() {
            Display::Flex
            } else {
                Display::None
        })
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let streaming_host: NodeId = view! {
        column {
            style: streaming_host_style
        }
    };
    let ctx_stream_host: Context = Context::current();
    let sc_stream_host: SceneHandle = ctx_stream_host.get_scene().clone();
    let (stream_slot_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_children: Vec<NodeId> =
                Context::with(ctx_stream_host.clone(), &build_streaming_slot);
            park_fullscreen_subtrees_from_host(
                &sc_stream_host,
                streaming_host,
                fs_parking_host,
                &next_children,
            );
            sc_stream_host.replace_children_safe(streaming_host, next_children);
        })
    });
    let stream_vis_scene: SceneHandle = Context::current().get_scene().clone();
    let (stream_vis_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let active: bool = streaming_sig.get();
            let want_disp: Display = if active { Display::Flex } else { Display::None };
            if !active {
                park_fullscreen_subtrees_from_host(
                    &stream_vis_scene,
                    streaming_host,
                    fs_parking_host,
                    &[],
                );
            }
            stream_vis_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(streaming_host)
                        && node.style_ref().get_layout().get_display() != want_disp
                    {
                        let _: &mut LayoutStyle =
                            node.get_mut_style().get_mut_layout().set_display(want_disp);
                        tree.mark_dirty(streaming_host, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(streaming_host, streaming_sync_scope);
            tree.attach_scope(streaming_host, stream_slot_scope);
            tree.attach_scope(streaming_host, stream_vis_scope);
        },
        (),
    );
    let draft_sig: Signal<String> = state.get_composer_draft();
    let slash_selected_idx: Signal<usize> = Signal::new(0);
    let slash_dismissed_sig: Signal<bool> = Signal::new(false);
    let slash_has_matches_sig: Signal<bool> = Signal::new(false);
    let slash_rendered_items_sig: Signal<Vec<(String, String, bool, String)>> =
        Signal::new(Vec::new());
    let slash_items_ref: Rc<RefCell<Vec<(String, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let slash_row_nodes_ref: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let slash_scroll_node_ref: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let prev_slash_query_ref: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let slash_items_sync: Rc<RefCell<Vec<(String, bool)>>> = Rc::clone(&slash_items_ref);
    let prev_slash_q_sync: Rc<RefCell<String>> = Rc::clone(&prev_slash_query_ref);
    let (slash_sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let head_opt: Option<String> = draft_sig
                .with(|raw: &String| {
                    let trimmed: &str = raw.trim_start();
                    if !trimmed.starts_with('/') || trimmed.contains('\n') {
                        None
                    } else {
                        Some(
                            trimmed
                                .split_whitespace()
                                .next()
                                .unwrap_or("/")
                                .to_ascii_lowercase(),
                        )
                    }
                })
                .flatten();
            let Some(head_query): Option<String> = head_opt else {
                if let Ok(mut prev_q) = prev_slash_q_sync.try_borrow_mut() {
                    prev_q.clear();
                }
                if let Ok(mut items_mut) = slash_items_sync.try_borrow_mut() {
                    items_mut.clear();
                }
                let _: bool = slash_dismissed_sig.set_if_changed(false);
                let _: bool = slash_selected_idx.set_if_changed(0);
                let _: bool = slash_has_matches_sig.set_if_changed(false);
                return;
            };
            let query_changed: bool = match prev_slash_q_sync.try_borrow_mut() {
                Ok(mut prev_q) => {
                    if *prev_q != head_query {
                        *prev_q = head_query.clone();
                        true
                    } else {
                        false
                    }
                }
                Err(_) => false,
            };
            if query_changed {
                let _: bool = slash_dismissed_sig.set_if_changed(false);
                let _: bool = slash_selected_idx.set_if_changed(0);
            }
            if slash_dismissed_sig.get() {
                let _: bool = slash_has_matches_sig.set_if_changed(false);
                return;
            }
            let slash_loc: AppLocale = locale_sig.get();
            let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
            let mut seen: BTreeSet<String> = BTreeSet::new();
            let mut merged: Vec<(String, String, bool, String)> = Vec::new();
            for snap in snaps.iter() {
                if !snap.get_enabled() {
                    continue;
                }
                let plugin_name: String = localized_plugin_name(
                    slash_loc,
                    snap.get_manifest().get_id(),
                    snap.get_manifest().get_name(),
                );
                for cmd in snap.get_manifest().get_commands().iter() {
                    let trig_low: String = cmd.get_trigger().to_ascii_lowercase();
                    if !trig_low.starts_with(head_query.as_str()) || !seen.insert(trig_low.clone())
                    {
                        continue;
                    }
                    let loc_desc: String = I18nLabels::slash_command_description(
                        slash_loc,
                        &trig_low,
                        cmd.get_description(),
                    );
                    let desc_line: String = if cmd.get_usage().trim().is_empty() {
                        loc_desc
                    } else {
                        format!("{} — {loc_desc}", cmd.get_usage())
                    };
                    let instant: bool = !cmd.get_usage().contains('<');
                    merged.push((
                        cmd.get_trigger().clone(),
                        desc_line,
                        instant,
                        plugin_name.clone(),
                    ));
                }
            }
            let core_source: &str = t(slash_loc, I18N_KEY_PLUGINS_TAB_CORE);
            for (cmd, desc, instant_exec) in HERMES_SLASH_SUGGESTIONS.iter().copied() {
                let trig_low: String = cmd.to_ascii_lowercase();
                if !trig_low.starts_with(head_query.as_str()) || !seen.insert(trig_low.clone()) {
                    continue;
                }
                let desc_line: String =
                    I18nLabels::slash_suggestion_hint(slash_loc, &trig_low, desc);
                merged.push((
                    cmd.to_string(),
                    desc_line,
                    instant_exec,
                    core_source.to_string(),
                ));
            }
            if merged.is_empty() {
                if let Ok(mut items_mut) = slash_items_sync.try_borrow_mut() {
                    items_mut.clear();
                }
                let _: bool = slash_has_matches_sig.set_if_changed(false);
                return;
            }
            let meta_items: Vec<(String, bool)> = merged
                .iter()
                .map(|(c, _, inst, _): &(String, String, bool, String)| (c.clone(), *inst))
                .collect();
            if let Ok(mut items_mut) = slash_items_sync.try_borrow_mut() {
                *items_mut = meta_items;
            }
            let cur_sel: usize = slash_selected_idx
                .get_untracked()
                .min(merged.len().saturating_sub(1));
            let _: bool = slash_selected_idx.set_if_changed(cur_sel);
            let _: bool = slash_rendered_items_sig.set_if_changed(merged);
            let _: bool = slash_has_matches_sig.set_if_changed(true);
        })
    });
    let slash_rows_build: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&slash_row_nodes_ref);
    let slash_scroll_build: Rc<Cell<Option<NodeId>>> = Rc::clone(&slash_scroll_node_ref);
    let st_slash: AgentClientState = state.clone();
    let build_slash_suggestions = move || -> Vec<NodeId> {
        let merged: Vec<(String, String, bool, String)> = slash_rendered_items_sig.get();
        if merged.is_empty() {
            if let Ok(mut rows_mut) = slash_rows_build.try_borrow_mut() {
                rows_mut.clear();
            }
            slash_scroll_build.set(None);
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let slash_loc: AppLocale = locale_sig.get();
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let cur_sel: usize = slash_selected_idx
            .get_untracked()
            .min(merged.len().saturating_sub(1));
        let mut items: Vec<NodeId> = Vec::with_capacity(merged.len());
        for (idx, (cmd, desc, instant_exec, source_name)) in merged.into_iter().enumerate() {
            let st_pick: AgentClientState = st_slash.clone();
            let draft_target: Signal<String> = draft_sig;
            let cmd_action: String = cmd.clone();
            let is_selected: bool = idx == cur_sel;
            let on_pick = move |_: &Event| {
                if instant_exec {
                    let _: bool = draft_target.set(String::new());
                    st_pick.submit_user_input(&cmd_action);
                } else {
                    let _: bool = draft_target.set(format!("{cmd_action} "));
                    let _: bool = slash_dismissed_sig.set_if_changed(true);
                }
            };
            let cmd_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.get_primary())
                Flex::Shrink(FlexFactor::None)
            };
            let desc_style: Style = style! {
                Text::Size(Length::Number(11.5))
                Text::Color(lp.get_muted_foreground())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
            };
            let src_pill_style: Style = style! {
                Width::Size(Length::FitContent)
                Text::Size(Length::Number(10.5))
                Text::Weight(FontWeight::Medium)
                Text::Color(lp.get_muted_foreground())
                Paint::Background(lp.get_muted())
                Paint::Radius(Length::Number(lg.get_radius_sm()))
                Space::Padding(Edges::new(2.0, 6.0, 2.0, 6.0))
                Flex::Shrink(FlexFactor::None)
            };
            let item_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::Shrink(FlexFactor::None)
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::new(5.0, SPACE_SM, 5.0, SPACE_SM))
                Paint::Background(if is_selected { lp.get_accent() } else { COLOR_TRANSPARENT })
                Paint::Radius(Length::Number(lg.get_radius_sm()))
                Interact::Cursor(CursorIcon::Pointer)
            };
            let slash_item_a11y: String = format!("{cmd} · {desc}");
            let row_node: NodeId = view! {
                row {
                    style: item_row_style
                    role: A11yRole::MenuItem
                    a11y_label: slash_item_a11y
                    on_click: on_pick
                    text {
                        style: cmd_style
                        { cmd }
                    }
                    text {
                        style: desc_style
                        { desc }
                    }
                    text {
                        style: src_pill_style
                        { source_name }
                    }
                }
            };
            let hover_paint: PaintStyle = style! {
                Paint::Background(lp.get_accent())
                Paint::Radius(Length::Number(lg.get_radius_sm()))
            }
            .get_paint();
            let row_ctx: Context = Context::current();
            row_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(row_node) {
                        let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                        let _: &mut InteractionState =
                            node.get_mut_interaction().set_focusable(true);
                    }
                },
                (),
            );
            items.push(row_node);
        }
        if let Ok(mut rows_mut) = slash_rows_build.try_borrow_mut() {
            *rows_mut = items.clone();
        }
        let slash_cap_h: f32 = if is_compact {
            CHAT_SLASH_POPOVER_MAX_H_MOBILE_PX
        } else {
            CHAT_SLASH_POPOVER_MAX_H_DESKTOP_PX
        };
        let tray_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Max(Length::Number(slash_cap_h))
            Height::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Paint::Background(lp.get_card())
            Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
            Paint::Radius(Length::Number(lg.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Flex::Shrink(FlexFactor::One)
        };
        let scroll_list_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Number(0.0))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(2.0))
            Space::Padding(Edges::new(
                4.0,
                if is_compact { 4.0 } else { DESKTOP_SCROLLBAR_GUTTER_PX },
                4.0,
                4.0,
            ))
            Layout::Overflow(Overflow::Scroll)
            Interact::StopScroll(Toggle::On)
        };
        let scroll_list: NodeId = view! {
            scroll {
                style: scroll_list_style
            }
        };
        let tray: NodeId = view! {
            column {
                style: tray_style
                role: A11yRole::Menu
                a11y_label: t(slash_loc, I18N_KEY_CHAT_A11Y_SLASH_SUGGESTIONS).to_string()
                { scroll_list }
            }
        };
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for item in items {
                    tree.append_child(scroll_list, item);
                }
                tree.set_scroll_offset(scroll_list, Point::new(0.0, 0.0));
            },
            (),
        );
        slash_scroll_build.set(Some(scroll_list));
        mark_chat_nodes_theme_owned(&[tray, scroll_list]);
        vec![tray]
    };
    let slash_host_style: Style = style! {
        Layout::Position(Position::Fixed)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME + 3))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
        Interact::StopScroll(Toggle::On)
        Layout::Display(Display::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let slash_host: NodeId = view! {
        portal {
            style: slash_host_style
            bind_children: build_slash_suggestions
        }
    };
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(slash_host, slash_sync_scope);
        },
        (),
    );
    let voice_recording_sig: Signal<bool> = state.get_voice_is_recording();
    let voice_busy_sig: Signal<bool> = state.get_voice_busy();
    let voice_notice_sig: Signal<String> = state.get_voice_notice();
    let voice_notice_err_sig: Signal<bool> = state.get_voice_notice_is_error();
    let voice_call_open_sig: Signal<bool> = state.get_voice_call_open();
    let queued_prompts_sig: Signal<Vec<String>> = state.get_queued_user_prompts();
    let camera_active_sig: Signal<bool> = state.get_camera_active();
    let screen_share_active_sig: Signal<bool> = state.get_screen_share_active();
    let st_vision: AgentClientState = state.clone();
    let build_vision_preview_strip = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cam_on: bool = camera_active_sig.get();
        let scr_on: bool = screen_share_active_sig.get();
        if !cam_on && !scr_on {
            return Vec::new();
        }
        let mut cards: Vec<NodeId> = Vec::with_capacity(2);
        if cam_on {
            cards.push(mount_live_vision_preview_card(
                VisionCaptureSource::Camera,
                is_compact,
                &st_vision,
                live_tok,
            ));
        }
        if scr_on {
            cards.push(mount_live_vision_preview_card(
                VisionCaptureSource::Screen,
                is_compact,
                &st_vision,
                live_tok,
            ));
        }
        let strip_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(8.0))
            Flex::Shrink(FlexFactor::None)
            Width::Min(Length::Number(0.0))
        };
        let strip: NodeId = view! {
            row {
                style: strip_style
                role: A11yRole::Group
                a11y_label: t(st_vision.active_locale_untracked(), I18N_KEY_CHAT_A11Y_VISION_STRIP).to_string()
            }
        };
        let ctx_v: Context = Context::current();
        ctx_v.get_scene().with_write(
            |tree: &mut SceneTree| {
                for card in cards {
                    tree.append_child(strip, card);
                }
            },
            (),
        );
        mark_chat_nodes_theme_owned(&[strip]);
        vec![strip]
    };
    let init_has_vision: bool =
        camera_active_sig.get_untracked() || screen_share_active_sig.get_untracked();
    let vision_preview_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
        Width::Min(Length::Number(0.0))
        if init_has_vision { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let vision_preview_host: NodeId = view! {
        column {
            style: vision_preview_host_style
            bind_children: build_vision_preview_strip
        }
    };
    let tb_loc_init: AppLocale = state.active_locale_untracked();
    let plus_menu_open_sig: Signal<bool> = state.get_composer_plus_menu_open();
    let plus_menu_ever_opened: Signal<bool> = Signal::new(plus_menu_open_sig.get_untracked());
    let st_plus_menu: AgentClientState = state.clone();
    let build_plus_menu = move || -> Vec<NodeId> {
        if !plus_menu_ever_opened.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let _cam: bool = camera_active_sig.get();
        let _scr: bool = screen_share_active_sig.get();
        let _loc: AppLocale = locale_sig.get();
        let menu_node: NodeId =
            mount_composer_plus_menu(&st_plus_menu, plus_menu_open_sig, is_compact, live_tok);
        mark_chat_nodes_theme_owned(&[menu_node]);
        vec![menu_node]
    };
    let plus_menu_backdrop_style: Style = style! {
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME + 2))
        Layout::Display(Display::None)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopEvent(Toggle::On)
        Interact::StopScroll(Toggle::On)
    }
    .disable_auto_interactive_tint(true);
    let plus_menu_backdrop: NodeId = view! {
        portal {
            style: plus_menu_backdrop_style
        }
    };
    let mut ctx_plus_menu: Context = Context::current();
    ctx_plus_menu.on_pointer_down(plus_menu_backdrop, move |ev: &Event| {
        if ev.get_target() == plus_menu_backdrop {
            let _: bool = plus_menu_open_sig.set_if_changed(false);
        }
    });
    ctx_plus_menu.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(plus_menu_backdrop) {
                let _: &mut PaintStyle = node
                    .get_mut_style()
                    .get_mut_paint()
                    .set_cursor(CursorIcon::Default);
            }
        },
        (),
    );
    let plus_menu_host_style: Style = style! {
        Layout::Position(Position::Fixed)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME + 3))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Start)
        Layout::Overflow(Overflow::Hidden)
        Interact::StopEvent(Toggle::On)
        Interact::StopScroll(Toggle::On)
        Layout::Display(Display::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let plus_menu_host: NodeId = view! {
        portal {
            style: plus_menu_host_style
            bind_children: build_plus_menu
        }
    };
    let model_picker_open_sig: Signal<bool> = state.get_composer_model_picker_open();
    let model_picker_ever_opened: Signal<bool> = Signal::new(model_picker_open_sig.get_untracked());
    let st_model_picker: AgentClientState = state.clone();
    let build_model_picker = move || -> Vec<NodeId> {
        if !model_picker_ever_opened.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let _active_target: ThreadExecutionTarget = active_target_sig.get();
        let _loc: AppLocale = locale_sig.get();
        let menu_node: NodeId = mount_composer_model_picker_menu(
            &st_model_picker,
            model_picker_open_sig,
            is_compact,
            live_tok,
        );
        mark_chat_nodes_theme_owned(&[menu_node]);
        vec![menu_node]
    };
    let model_picker_backdrop_style: Style = style! {
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME + 2))
        Layout::Display(Display::None)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopEvent(Toggle::On)
        Interact::StopScroll(Toggle::On)
    }
    .disable_auto_interactive_tint(true);
    let model_picker_backdrop: NodeId = view! {
        portal {
            style: model_picker_backdrop_style
        }
    };
    let model_picker_host_style: Style = style! {
        Layout::Position(Position::Fixed)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME + 3))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Start)
        Layout::Overflow(Overflow::Hidden)
        Interact::StopEvent(Toggle::On)
        Interact::StopScroll(Toggle::On)
        Layout::Display(Display::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let model_picker_host: NodeId = view! {
        portal {
            style: model_picker_host_style
            bind_children: build_model_picker
        }
    };
    let mut ctx_model_picker: Context = Context::current();
    ctx_model_picker.on_pointer_down(model_picker_backdrop, move |ev: &Event| {
        if ev.get_target() == model_picker_backdrop {
            let _: bool = model_picker_open_sig.set_if_changed(false);
        }
    });
    ctx_model_picker.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(model_picker_backdrop) {
                let _: &mut PaintStyle = node
                    .get_mut_style()
                    .get_mut_paint()
                    .set_cursor(CursorIcon::Default);
            }
        },
        (),
    );
    let attach_btn: NodeId = mount_permanent_composer_icon_btn(
        ICON_KEY_PLUS,
        t(tb_loc_init, I18N_KEY_CHAT_A11Y_ATTACH_BTN),
        is_compact,
        move || {
            let open_now: bool = plus_menu_open_sig.get();
            let has_att: bool = !pending_attachments_sig.get().is_empty();
            let has_media: bool = camera_active_sig.get() || screen_share_active_sig.get();
            if (open_now || has_att) || has_media {
                ComposerChipTone::PrimaryActive
            } else {
                ComposerChipTone::Neutral
            }
        },
        tokens,
        move |_: &Event| {
            let next_open: bool = !plus_menu_open_sig.get_untracked();
            if next_open {
                let _: bool = model_picker_open_sig.set_if_changed(false);
            }
            let _: bool = plus_menu_open_sig.set_if_changed(next_open);
        },
    );
    let mic_btn: NodeId = mount_push_to_talk_mic_btn(
        state,
        tokens,
        is_compact,
        voice_recording_sig,
        voice_busy_sig,
    );
    let st_call: AgentClientState = state.clone();
    let call_btn: NodeId = mount_permanent_composer_icon_btn(
        ICON_KEY_PHONE,
        t(tb_loc_init, I18N_KEY_CHAT_A11Y_VOICE_CALL_BTN),
        is_compact,
        move || {
            if voice_call_open_sig.get() {
                ComposerChipTone::PrimaryActive
            } else {
                ComposerChipTone::Neutral
            }
        },
        tokens,
        move |_: &Event| {
            let _: bool = plus_menu_open_sig.set_if_changed(false);
            let _: bool = model_picker_open_sig.set_if_changed(false);
            st_call.start_voice_call();
        },
    );
    let voice_notice_node: NodeId = mount_composer_voice_notice(
        tokens,
        is_compact,
        voice_recording_sig,
        voice_busy_sig,
        voice_notice_sig,
        voice_notice_err_sig,
        locale_sig,
    );
    let ctx_perm_tb: Context = Context::current();
    let h_voice_vis: SceneHandle = ctx_perm_tb.get_scene().clone();
    let (voice_vis_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let snaps: Vec<PluginStatusSnapshot> = snaps_sig.get();
            let voice_on: bool = snaps.iter().any(|snap: &PluginStatusSnapshot| {
                snap.get_manifest().get_id() == PLUGIN_ID_BUILTIN_VOICE && snap.get_enabled()
            });
            let target_disp: Display = if voice_on {
                Display::Flex
            } else {
                Display::None
            };
            h_voice_vis.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(mic_btn)
                        && node.style_ref().get_layout().get_display() != target_disp
                    {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(target_disp);
                        tree.mark_dirty(mic_btn, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    let st_mode_btn: AgentClientState = state.clone();
    let mode_init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let mode_init_is_int: bool =
        prefs_sig.get_untracked().get_send_dispatch_mode() == SendDispatchMode::Interrupt;
    let mode_init_show: bool =
        streaming_sig.get_untracked() || !queued_prompts_sig.get_untracked().is_empty();
    let mode_init_tone: ComposerChipTone = if mode_init_is_int {
        ComposerChipTone::WarningActive
    } else {
        ComposerChipTone::Neutral
    };
    let (mode_bg, mode_fg, mode_border, mode_hov_bg): (Color, Color, Color, Color) =
        resolve_composer_chip_colors(mode_init_tone, mode_init_tok.get_palette());
    let mode_tone_sig: Signal<ComposerChipTone> = Signal::new(mode_init_tone);
    let mode_icon_style: Style = style! {
        Width::Size(Length::Number(CHAT_TOOLBAR_CHIP_ICON_PX))
        Height::Size(Length::Number(CHAT_TOOLBAR_CHIP_ICON_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let paint_mode_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_pal: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let (_, fg, _, _): (Color, Color, Color, Color) =
            resolve_composer_chip_colors(mode_tone_sig.get_untracked(), cur_pal);
        draw_exquisite_icon_by_key(ICON_KEY_SEND, bounds, dl, fg);
    };
    let mode_lbl_style: Style = style! {
        Text::Size(Length::Number(CHAT_TOOLBAR_CHIP_FONT_PX))
        Text::Weight(FontWeight::Medium)
        Text::Color(mode_fg)
        Text::Overflow(TextOverflow::Clip)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let tb_btn_h: f32 = if is_compact {
        CHAT_TOOLBAR_TOUCH_TARGET_MOBILE_PX
    } else {
        CHAT_TOOLBAR_CHIP_HEIGHT_PX
    };
    let mode_chip_style: Style = style! {
        if mode_init_show { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
        Width::Size(Length::FitContent)
        Width::Max(Length::Percent(100.0))
        Height::Size(Length::Number(tb_btn_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(CHAT_TOOLBAR_CHIP_GAP_PX))
        Space::Padding(Edges::new(0.0, CHAT_TOOLBAR_CHIP_PAD_X_PX, 0.0, CHAT_TOOLBAR_CHIP_PAD_X_PX))
        Paint::Background(mode_bg)
        Paint::Border(Border::new(mode_init_tok.get_geometry().get_border_width(), mode_border))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let mode_init_label: String = if mode_init_is_int {
        t(tb_loc_init, I18N_KEY_COMPOSER_INTERRUPT).to_string()
    } else {
        t(tb_loc_init, I18N_KEY_COMPOSER_QUEUE).to_string()
    };
    let mut mode_icon_node: NodeId = NodeId::default();
    let mut mode_txt_node: NodeId = NodeId::default();
    let mode_chip: NodeId = view! {
        row {
            style: mode_chip_style
            role: A11yRole::Button
            a11y_label: t(tb_loc_init, I18N_KEY_CHAT_A11Y_DISPATCH_TOGGLE).to_string()
            on_click: move |_: &Event| {
                let _: SendDispatchMode = st_mode_btn.toggle_send_dispatch_mode();
            }
            canvas {
                node_ref: mode_icon_node
                style: mode_icon_style
                painter: paint_mode_icon
            }
            text {
                node_ref: mode_txt_node
                style: mode_lbl_style
                { mode_init_label }
            }
        }
    };
    let mode_hov_sig: Signal<bool> = Signal::new(false);
    let mode_press_sig: Signal<bool> = Signal::new(false);
    let mut ctx_mode: Context = Context::current();
    ctx_mode.on_pointer_enter(mode_chip, move |_: &Event| {
        let _: bool = mode_hov_sig.set_if_changed(true);
    });
    ctx_mode.on_pointer_leave(mode_chip, move |_: &Event| {
        let _: bool = mode_hov_sig.set_if_changed(false);
        let _: bool = mode_press_sig.set_if_changed(false);
    });
    ctx_mode.on_pointer_down(mode_chip, move |_: &Event| {
        let _: bool = mode_press_sig.set_if_changed(true);
    });
    ctx_mode.on_pointer_up(mode_chip, move |_: &Event| {
        let _: bool = mode_press_sig.set_if_changed(false);
    });
    ctx_mode.on_pointer_cancel(mode_chip, move |_: &Event| {
        let _: bool = mode_press_sig.set_if_changed(false);
    });
    let st_mode_eff: AgentClientState = state.clone();
    let h_mode_scene: SceneHandle = ctx_mode.get_scene().clone();
    let (mode_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let is_int: bool =
                prefs_sig.get().get_send_dispatch_mode() == SendDispatchMode::Interrupt;
            let show_mode_chip: bool = streaming_sig.get() || !queued_prompts_sig.get().is_empty();
            let next_mode_disp: Display = if show_mode_chip {
                Display::Flex
            } else {
                Display::None
            };
            let cur_loc: AppLocale = st_mode_eff.active_locale();
            let is_hov: bool = mode_hov_sig.get();
            let is_press: bool = mode_press_sig.get();
            let next_tone: ComposerChipTone = if is_int {
                ComposerChipTone::WarningActive
            } else {
                ComposerChipTone::Neutral
            };
            let _: bool = mode_tone_sig.set_if_changed(next_tone);
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let (idle_bg, fg, border, h_bg): (Color, Color, Color, Color) =
                resolve_composer_chip_colors(next_tone, lp);
            let eff_bg: Color = if is_press {
                lp.interaction_colors(InteractionRole::OutlineSurface, false, is_hov, true)
                    .get_bg()
            } else if is_hov {
                h_bg
            } else {
                idle_bg
            };
            let next_lbl: String = if is_int {
                t(cur_loc, I18N_KEY_COMPOSER_INTERRUPT).to_string()
            } else {
                t(cur_loc, I18N_KEY_COMPOSER_QUEUE).to_string()
            };
            let next_hover: PaintStyle = style! {
                Paint::Background(h_bg)
                Paint::Border(Border::new(lg.get_border_width(), border))
                Paint::Radius(Length::Number(RADIUS_PILL))
            }
            .get_paint();
            h_mode_scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(mode_chip) {
                        let disp_changed: bool =
                            node.style_ref().get_layout().get_display() != next_mode_disp;
                        if disp_changed {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(next_mode_disp);
                        }
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(eff_bg))
                            .set_border(Border::new(lg.get_border_width(), border));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                        let chip_dirty: u16 = if disp_changed {
                            DIRTY_LAYOUT | DIRTY_PAINT
                        } else {
                            DIRTY_PAINT
                        };
                        tree.mark_dirty(mode_chip, chip_dirty);
                    }
                    if let Some(tnode) = tree.get_node_mut(mode_txt_node) {
                        let text_changed: bool = !matches!(
                            tnode.get_kind(),
                            NodeKind::Text(cur) if cur.as_str() == next_lbl.as_str()
                        );
                        if text_changed {
                            let _: &mut SceneNode = tnode.set_kind(NodeKind::Text(next_lbl));
                        }
                        let _: &mut TextStyle = tnode.get_mut_style().get_mut_text().set_color(fg);
                        let txt_dirty: u16 = if text_changed {
                            let dirty_tl: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                            dirty_tl | DIRTY_PAINT
                        } else {
                            DIRTY_PAINT
                        };
                        tree.mark_dirty(mode_txt_node, txt_dirty);
                    }
                    tree.mark_dirty(mode_icon_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    let mode_init_hover: PaintStyle = style! {
        Paint::Background(mode_hov_bg)
        Paint::Border(Border::new(mode_init_tok.get_geometry().get_border_width(), mode_border))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    ctx_mode.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(mode_chip) {
                let _: &mut SceneNode = node.set_hover_style(Some(mode_init_hover));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            mark_chat_subtree_theme_owned(tree, mode_chip);
            tree.attach_scope(mode_chip, mode_scope);
        },
        (),
    );
    let st_clear_perm: AgentClientState = state.clone();
    let queue_init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let queue_init_pal: ThemePalette = queue_init_tok.get_palette();
    let queue_init_geo: ThemeGeometry = queue_init_tok.get_geometry();
    let (queue_init_bg, queue_init_fg, queue_init_border, queue_init_hov): (
        Color,
        Color,
        Color,
        Color,
    ) = resolve_composer_chip_colors(ComposerChipTone::AccentQueue, queue_init_pal);
    let queue_init_len: usize = queued_prompts_sig.get_untracked().len();
    let queue_init_display: Display = if queue_init_len > 0 {
        Display::Flex
    } else {
        Display::None
    };
    let queue_chip_style: Style = style! {
        Layout::Display(queue_init_display)
        Width::Size(Length::FitContent)
        Width::Max(Length::Percent(100.0))
        Height::Size(Length::Number(tb_btn_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(CHAT_TOOLBAR_CHIP_GAP_PX))
        Space::Padding(Edges::new(0.0, CHAT_TOOLBAR_CHIP_PAD_X_PX, 0.0, CHAT_TOOLBAR_CHIP_PAD_X_PX))
        Paint::Background(queue_init_bg)
        Paint::Border(Border::new(queue_init_geo.get_border_width(), queue_init_border))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let queue_icon_style: Style = style! {
        Width::Size(Length::Number(CHAT_TOOLBAR_CHIP_ICON_PX))
        Height::Size(Length::Number(CHAT_TOOLBAR_CHIP_ICON_PX))
        Flex::Shrink(FlexFactor::None)
    };
    let queue_close_icon_style: Style = style! {
        Width::Size(Length::Number(11.0))
        Height::Size(Length::Number(11.0))
        Flex::Shrink(FlexFactor::None)
    };
    let queue_txt_style: Style = style! {
        Text::Size(Length::Number(CHAT_TOOLBAR_CHIP_FONT_PX))
        Text::Weight(FontWeight::Medium)
        Text::Color(queue_init_fg)
        Text::Overflow(TextOverflow::Clip)
    };
    let queue_paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let (_, fg, _, _): (Color, Color, Color, Color) =
            resolve_composer_chip_colors(ComposerChipTone::AccentQueue, lp);
        draw_exquisite_icon_by_key(ICON_KEY_CLOCK, bounds, dl, fg);
    };
    let queue_paint_close = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let (_, fg, _, _): (Color, Color, Color, Color) =
            resolve_composer_chip_colors(ComposerChipTone::AccentQueue, lp);
        draw_exquisite_icon_by_key(ICON_KEY_CLOSE, bounds, dl, fg);
    };
    let queue_icon_node: NodeId = view! {
        canvas {
            style: queue_icon_style
            painter: queue_paint_icon
        }
    };
    let queue_init_count: String = queue_init_len.to_string();
    let queue_init_label: String = t_replace(
        tb_loc_init,
        I18N_KEY_CHAT_QUEUED_COUNT,
        &[(I18N_PH_COUNT, queue_init_count.as_str())],
    );
    let queue_txt_node: NodeId = view! {
        text {
            style: queue_txt_style
            { queue_init_label }
        }
    };
    let queue_close_node: NodeId = view! {
        canvas {
            style: queue_close_icon_style
            painter: queue_paint_close
        }
    };
    let queue_chip: NodeId = view! {
        row {
            style: queue_chip_style
            role: A11yRole::Button
            a11y_label: t(tb_loc_init, I18N_KEY_CHAT_A11Y_DISPATCH_CLEAR_QUEUE).to_string()
            on_click: move |_: &Event| {
                st_clear_perm.clear_queued_user_prompts();
            }
            { queue_icon_node }
            { queue_txt_node }
            { queue_close_node }
        }
    };
    let ctx_queue: Context = Context::current();
    let scene_queue: SceneHandle = ctx_queue.get_scene().clone();
    let (queue_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            let qlen: usize = queued_prompts_sig.get().len();
            let q_loc: AppLocale = locale_sig.get();
            let q_count_text: String = qlen.to_string();
            let q_label: String = t_replace(
                q_loc,
                I18N_KEY_CHAT_QUEUED_COUNT,
                &[(I18N_PH_COUNT, q_count_text.as_str())],
            );
            let (bg, fg, border, hov): (Color, Color, Color, Color) =
                resolve_composer_chip_colors(ComposerChipTone::AccentQueue, lp);
            let next_disp: Display = if qlen > 0 {
                Display::Flex
            } else {
                Display::None
            };
            let next_hover: PaintStyle = style! {
                Paint::Background(hov)
                Paint::Border(Border::new(lg.get_border_width(), border))
                Paint::Radius(Length::Number(RADIUS_PILL))
            }
            .get_paint();
            scene_queue.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(queue_chip) {
                        let disp_changed: bool =
                            node.style_ref().get_layout().get_display() != next_disp;
                        if disp_changed {
                            let _: &mut LayoutStyle =
                                node.get_mut_style().get_mut_layout().set_display(next_disp);
                        }
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(bg))
                            .set_border(Border::new(lg.get_border_width(), border));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                        let q_dirty: u16 = if disp_changed {
                            DIRTY_LAYOUT | DIRTY_PAINT
                        } else {
                            DIRTY_PAINT
                        };
                        tree.mark_dirty(queue_chip, q_dirty);
                    }
                    if let Some(tnode) = tree.get_node_mut(queue_txt_node) {
                        let text_changed: bool = !matches!(
                            tnode.get_kind(),
                            NodeKind::Text(cur) if cur.as_str() == q_label.as_str()
                        );
                        if text_changed {
                            let _: &mut SceneNode = tnode.set_kind(NodeKind::Text(q_label));
                        }
                        let _: &mut TextStyle = tnode.get_mut_style().get_mut_text().set_color(fg);
                        let txt_dirty: u16 = if text_changed {
                            let dirty_tl: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                            dirty_tl | DIRTY_PAINT
                        } else {
                            DIRTY_PAINT
                        };
                        tree.mark_dirty(queue_txt_node, txt_dirty);
                    }
                    tree.mark_dirty(queue_icon_node, DIRTY_PAINT);
                    tree.mark_dirty(queue_close_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    let queue_init_hover: PaintStyle = style! {
        Paint::Background(queue_init_hov)
        Paint::Border(Border::new(queue_init_geo.get_border_width(), queue_init_border))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    ctx_queue.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(queue_chip) {
                let _: &mut SceneNode = node.set_hover_style(Some(queue_init_hover));
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            mark_chat_subtree_theme_owned(tree, queue_chip);
            tree.attach_scope(queue_chip, queue_scope);
        },
        (),
    );
    let st_context: AgentClientState = state.clone();
    let pending_refresh_sig: Signal<PendingPromptRefresh> =
        state.get_active_pending_prompt_refresh();
    let locale_refresh_sig: Signal<AppLocale> = state.get_active_locale();
    let init_show_tele: bool = prefs_sig
        .try_with_ref_untracked(|p: &UserPreferences| {
            p.get_telemetry().get_show_composer_telemetry()
        })
        .unwrap_or(true);
    let init_ctx_pct: u8 = if init_show_tele {
        st_context.context_occupancy_pct()
    } else {
        0
    };
    let init_show_ring: bool = init_show_tele && init_ctx_pct > CHAT_CONTEXT_VISIBLE_THRESHOLD_PCT;
    let init_ctx_win: u64 = st_context.active_context_window_tokens();
    let init_ring_loc: AppLocale = locale_refresh_sig.get_untracked();
    let init_pending: PendingPromptRefresh = pending_refresh_sig.get_untracked();
    let init_has_refresh: bool = init_pending.any();
    let init_ctx_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let init_ctx_pal: ThemePalette = init_ctx_tok.get_palette();
    let init_ctx_geo: ThemeGeometry = init_ctx_tok.get_geometry();
    let init_ring_tone: ComposerChipTone = if init_ctx_pct >= CHAT_CONTEXT_RING_WARN_PCT {
        ComposerChipTone::WarningActive
    } else {
        ComposerChipTone::Neutral
    };
    let (init_ring_bg, init_ring_fg, init_ring_border, init_ring_hov): (
        Color,
        Color,
        Color,
        Color,
    ) = resolve_composer_chip_colors(init_ring_tone, init_ctx_pal);
    let ring_pct_cell: Rc<Cell<u8>> = Rc::new(Cell::new(init_ctx_pct));
    let ring_tok_cell: Rc<Cell<ThemeTokens>> = Rc::new(Cell::new(init_ctx_tok));
    let ring_pct_paint: Rc<Cell<u8>> = Rc::clone(&ring_pct_cell);
    let ring_tok_paint: Rc<Cell<ThemeTokens>> = Rc::clone(&ring_tok_cell);
    let ring_canvas_style: Style = style! {
        Width::Size(Length::Number(CHAT_CONTEXT_RING_CANVAS_PX))
        Height::Size(Length::Number(CHAT_CONTEXT_RING_CANVAS_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let ring_lbl_style: Style = style! {
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(init_ring_fg)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let ring_chip_style: Style = style! {
        if init_show_ring { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(tb_btn_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(5.0))
        Space::Padding(Edges::new(0.0, 8.0, 0.0, 6.0))
        Paint::Background(init_ring_bg)
        Paint::Border(Border::new(init_ctx_geo.get_border_width(), init_ring_border))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let init_ring_pct_text: String = format!("{init_ctx_pct}%");
    let init_ring_win_compact: String = AgentClientState::format_compact_tokens(init_ctx_win);
    let init_ring_a11y: String = format!(
        "{}: {init_ctx_pct}% ({init_ring_win_compact})",
        t(init_ring_loc, I18N_KEY_CHAT_A11Y_CONTEXT_RING)
    );
    let st_ctx_ring: AgentClientState = st_context.clone();
    let mut ring_canvas_node: NodeId = NodeId::default();
    let mut ring_lbl_node: NodeId = NodeId::default();
    let ring_pill: NodeId = view! {
        row {
            style: ring_chip_style
            role: A11yRole::Button
            a11y_label: init_ring_a11y
            on_click: move |_: &Event| {
                if st_ctx_ring.context_occupancy_pct() > 0 {
                    let _: bool =
                    st_ctx_ring.compact_active_conversation(SET_COMPACT_TRIGGER_MANUAL);
                } else {
                    st_ctx_ring.toggle_chat_inspector_tab(ChatInspectorTab::Charter);
                }
            }
            canvas {
                node_ref: ring_canvas_node
                style: ring_canvas_style
                painter: move |bounds: Rect, dl: &mut DisplayList| {
                    draw_context_ring_gauge(
                        ring_pct_paint.get(),
                        bounds,
                        dl,
                        ring_tok_paint.get(),
                    );
                }
            }
            text {
                node_ref: ring_lbl_node
                style: ring_lbl_style
                { init_ring_pct_text }
            }
        }
    };
    let ring_init_hover: PaintStyle = style! {
        Paint::Background(init_ring_hov)
        Paint::Border(Border::new(init_ctx_geo.get_border_width(), init_ring_border))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    attach_chat_hover_paint(ring_pill, ring_init_hover);
    let (init_ref_bg, init_ref_fg, init_ref_border, init_ref_hov): (Color, Color, Color, Color) =
        resolve_composer_chip_colors(ComposerChipTone::WarningActive, init_ctx_pal);
    let refresh_dot_style: Style = style! {
        Width::Size(Length::Number(6.0))
        Height::Size(Length::Number(6.0))
        Paint::Background(init_ref_fg)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let refresh_lbl_style: Style = style! {
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::Medium)
        Text::Color(init_ref_fg)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let refresh_chip_style: Style = style! {
        if init_has_refresh { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(tb_btn_h))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(5.0))
        Space::Padding(Edges::new(0.0, 9.0, 0.0, 7.0))
        Paint::Background(init_ref_bg)
        Paint::Border(Border::new(init_ctx_geo.get_border_width(), init_ref_border))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::Cursor(CursorIcon::Pointer)
    };
    let init_ref_label: String = if init_has_refresh {
        t(init_ring_loc, I18N_KEY_CHAT_PROMPT_REFRESH_PILL).to_string()
    } else {
        String::new()
    };
    let init_ref_cats: Vec<&'static str> = init_pending.summary_labels();
    let init_ref_a11y: String = if init_ref_cats.is_empty() {
        t(init_ring_loc, I18N_KEY_CHAT_PROMPT_REFRESH_A11Y).to_string()
    } else {
        format!(
            "{} ({})",
            t(init_ring_loc, I18N_KEY_CHAT_PROMPT_REFRESH_A11Y),
            init_ref_cats.join(", ")
        )
    };
    let st_refresh: AgentClientState = st_context.clone();
    let mut refresh_dot_node: NodeId = NodeId::default();
    let mut refresh_lbl_node: NodeId = NodeId::default();
    let refresh_pill: NodeId = view! {
        row {
            style: refresh_chip_style
            role: A11yRole::Button
            a11y_label: init_ref_a11y.clone()
            on_click: move |_: &Event| {
                let _: bool = st_refresh.compact_active_conversation(COMPACT_TRIGGER_REFRESH);
            }
            row {
                node_ref: refresh_dot_node
                style: refresh_dot_style
            }
            text {
                node_ref: refresh_lbl_node
                style: refresh_lbl_style
                { init_ref_label }
            }
        }
    };
    let refresh_init_hover: PaintStyle = style! {
        Paint::Background(init_ref_hov)
        Paint::Border(Border::new(init_ctx_geo.get_border_width(), init_ref_border))
    }
    .get_paint();
    attach_chat_hover_paint(refresh_pill, refresh_init_hover);
    let st_toolbar: AgentClientState = state.clone();
    let build_composer_dynamic_chips = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let staged_attachments: Vec<LlmMediaAttachment> = pending_attachments_sig.get();
        let mut chips: Vec<NodeId> = Vec::with_capacity(staged_attachments.len());
        let att_loc: AppLocale = locale_sig.get();
        let remove_prefix: &str = t(att_loc, I18N_KEY_CHAT_A11Y_ATTACH_REMOVE);
        for (att_idx, att) in staged_attachments.iter().enumerate() {
            let st_rm: AgentClientState = st_toolbar.clone();
            let short_name: String = take_graphemes(att.get_filename(), 18).to_string();
            let chip_label: String =
                if att.is_image() || att.is_video() || att.is_audio() || att.is_pdf() {
                    format!(
                        "{}{CHAT_CALL_TARGET_SEP}{short_name}",
                        att.media_badge_label()
                    )
                } else {
                    short_name
                };
            let remove_label: String = format!("{remove_prefix}: {}", att.get_filename());
            let att_chip: NodeId = mount_dismissible_composer_chip(
                ICON_KEY_FILES,
                &chip_label,
                &remove_label,
                ComposerChipTone::AccentQueue,
                live_tok,
                move |_: &Event| {
                    st_rm.remove_pending_attachment(att_idx);
                },
            );
            chips.push(att_chip);
        }
        mark_chat_nodes_theme_owned(&chips);
        chips
    };
    let tb_gap: f32 = if is_compact {
        CHAT_TOOLBAR_ROW_GAP_COMPACT_PX
    } else {
        CHAT_TOOLBAR_ROW_GAP_PX
    };
    let init_has_attachments: bool = !pending_attachments_sig.get_untracked().is_empty();
    let attachments_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Wrap(FlexWrap::Wrap)
        Space::Gap(Length::Number(tb_gap))
        Flex::Shrink(FlexFactor::None)
        if init_has_attachments { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let attachments_host: NodeId = view! {
        row {
            style: attachments_host_style
            bind_children: build_composer_dynamic_chips
        }
    };
    let context_chip_row_style: Style = style! {
        Width::Max(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(tb_gap))
        Flex::Shrink(FlexFactor::None)
        if init_show_ring || init_has_refresh {
            Layout::Display(Display::Flex)
        } else {
            Layout::Display(Display::None)
        }
    };
    let context_chip_row: NodeId = view! {
        row {
            style: context_chip_row_style
            { ring_pill }
            { refresh_pill }
        }
    };
    let ctx_chip_scene: SceneHandle = Context::current().get_scene().clone();
    let prev_ctx_chip_state: Cell<(bool, u8, u64, AppLocale, bool, ThemeKey)> = Cell::new((
        init_show_ring,
        init_ctx_pct,
        init_ctx_win,
        init_ring_loc,
        init_has_refresh,
        init_ctx_tok.key(),
    ));
    let prev_ref_a11y_cell: RefCell<String> = RefCell::new(init_ref_a11y);
    let (ctx_chip_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let show_tele: bool = prefs_sig
                .with_ref(|p: &UserPreferences| p.get_telemetry().get_show_composer_telemetry());
            let pending_now: PendingPromptRefresh = pending_refresh_sig.get();
            let has_pending_refresh: bool = pending_now.any();
            let _msg_len: usize = messages_sig.with_ref(Vec::len);
            let _tele_len: usize = raw_telemetry_sig.with_ref(String::len);
            let _store_len: usize =
                store_sig.with_ref(|st: &ModelConfigStore| st.get_profiles().len());
            let cur_loc: AppLocale = locale_refresh_sig.get();
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let ctx_pct: u8 = if show_tele {
                st_context.context_occupancy_pct()
            } else {
                0
            };
            let show_ring: bool = show_tele && ctx_pct > CHAT_CONTEXT_VISIBLE_THRESHOLD_PCT;
            let ctx_win: u64 = if show_ring {
                st_context.active_context_window_tokens()
            } else {
                prev_ctx_chip_state.get().2
            };
            let next_ref_a11y: String = if has_pending_refresh {
                let base_a11y: &str = t(cur_loc, I18N_KEY_CHAT_PROMPT_REFRESH_A11Y);
                let categories: Vec<&'static str> = pending_now.summary_labels();
                if categories.is_empty() {
                    base_a11y.to_string()
                } else {
                    format!("{base_a11y} ({})", categories.join(", "))
                }
            } else {
                String::new()
            };
            let prev_state: (bool, u8, u64, AppLocale, bool, ThemeKey) = prev_ctx_chip_state.get();
            let next_state: (bool, u8, u64, AppLocale, bool, ThemeKey) = (
                show_ring,
                ctx_pct,
                ctx_win,
                cur_loc,
                has_pending_refresh,
                live_tok.key(),
            );
            let ref_a11y_changed: bool = has_pending_refresh
                && prev_ref_a11y_cell
                    .try_borrow()
                    .map(|prev: Ref<'_, String>| prev.as_str() != next_ref_a11y.as_str())
                    .unwrap_or(true);
            if next_state == prev_state && !ref_a11y_changed {
                return;
            }
            prev_ctx_chip_state.set(next_state);
            if ref_a11y_changed && let Ok(mut slot) = prev_ref_a11y_cell.try_borrow_mut() {
                *slot = next_ref_a11y.clone();
            }
            let ring_disp_changed: bool = prev_state.0 != show_ring;
            let ring_pct_changed: bool = prev_state.1 != ctx_pct;
            let ring_win_changed: bool = prev_state.2 != ctx_win;
            let loc_changed: bool = prev_state.3 != cur_loc;
            let refresh_disp_changed: bool = prev_state.4 != has_pending_refresh;
            let theme_changed: bool = prev_state.5 != live_tok.key();
            let prev_warn: bool = prev_state.1 >= CHAT_CONTEXT_RING_WARN_PCT;
            let next_warn: bool = ctx_pct >= CHAT_CONTEXT_RING_WARN_PCT;
            let ring_paint_changed: bool = theme_changed || prev_warn != next_warn;
            ring_pct_cell.set(ctx_pct);
            ring_tok_cell.set(live_tok);
            let lp: ThemePalette = live_tok.get_palette();
            let lg: ThemeGeometry = live_tok.get_geometry();
            ctx_chip_scene.with_write(
                |tree: &mut SceneTree| {
                    if ring_disp_changed || refresh_disp_changed {
                        let next_row_disp: Display = if show_ring || has_pending_refresh {
                            Display::Flex
                        } else {
                            Display::None
                        };
                        if let Some(row_node) = tree.get_node_mut(context_chip_row)
                            && row_node.style_ref().get_layout().get_display() != next_row_disp
                        {
                            let _: &mut LayoutStyle = row_node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(next_row_disp);
                            tree.mark_dirty(context_chip_row, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if ring_disp_changed
                        || ring_paint_changed
                        || ring_pct_changed
                        || ring_win_changed
                        || loc_changed
                    {
                        let ring_tone: ComposerChipTone = if next_warn {
                            ComposerChipTone::WarningActive
                        } else {
                            ComposerChipTone::Neutral
                        };
                        let (r_bg, r_fg, r_border, r_hov): (Color, Color, Color, Color) =
                            resolve_composer_chip_colors(ring_tone, lp);
                        if let Some(node) = tree.get_node_mut(ring_pill) {
                            if ring_disp_changed {
                                let next_disp: Display = if show_ring {
                                    Display::Flex
                                } else {
                                    Display::None
                                };
                                let _: &mut LayoutStyle =
                                    node.get_mut_style().get_mut_layout().set_display(next_disp);
                            }
                            if ring_paint_changed {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(r_bg))
                                    .set_border(Border::new(lg.get_border_width(), r_border));
                                let r_hover_style: PaintStyle = style! {
                                    Paint::Background(r_hov)
                                    Paint::Border(Border::new(lg.get_border_width(), r_border))
                                    Paint::Radius(Length::Number(RADIUS_PILL))
                                }
                                .get_paint();
                                let _: &mut SceneNode = node.set_hover_style(Some(r_hover_style));
                            }
                            let ring_a11y_changed: bool =
                                [ring_pct_changed, ring_win_changed, loc_changed]
                                    .into_iter()
                                    .any(|flag: bool| flag);
                            if ring_a11y_changed && let Some(a11y) = node.get_mut_a11y().as_mut() {
                                let win_compact: String =
                                    AgentClientState::format_compact_tokens(ctx_win);
                                let ring_a11y_lbl: &str =
                                    t(cur_loc, I18N_KEY_CHAT_A11Y_CONTEXT_RING);
                                let _: &mut A11yProps = a11y.set_label(format!(
                                    "{ring_a11y_lbl}: {ctx_pct}% ({win_compact})"
                                ));
                            }
                            let pill_dirty: u16 = if ring_disp_changed {
                                DIRTY_LAYOUT | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(ring_pill, pill_dirty);
                        }
                        if (ring_pct_changed || theme_changed) && show_ring {
                            tree.mark_dirty(ring_canvas_node, DIRTY_PAINT);
                        }
                        if (ring_pct_changed || ring_paint_changed)
                            && let Some(tnode) = tree.get_node_mut(ring_lbl_node)
                        {
                            if ring_pct_changed {
                                let _: &mut SceneNode =
                                    tnode.set_kind(NodeKind::Text(format!("{ctx_pct}%")));
                            }
                            if ring_paint_changed {
                                let _: &mut TextStyle =
                                    tnode.get_mut_style().get_mut_text().set_color(r_fg);
                            }
                            let lbl_dirty: u16 = if ring_pct_changed {
                                let dirty_tl: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                                dirty_tl | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(ring_lbl_node, lbl_dirty);
                        }
                    }
                    let refresh_any_changed: bool = [
                        refresh_disp_changed,
                        theme_changed,
                        loc_changed,
                        ref_a11y_changed,
                    ]
                    .into_iter()
                    .any(|flag: bool| flag);
                    if refresh_any_changed {
                        let (rf_bg, rf_fg, rf_border, rf_hov): (Color, Color, Color, Color) =
                            resolve_composer_chip_colors(ComposerChipTone::WarningActive, lp);
                        if let Some(node) = tree.get_node_mut(refresh_pill) {
                            if refresh_disp_changed {
                                let next_disp: Display = if has_pending_refresh {
                                    Display::Flex
                                } else {
                                    Display::None
                                };
                                let _: &mut LayoutStyle =
                                    node.get_mut_style().get_mut_layout().set_display(next_disp);
                            }
                            if theme_changed {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(rf_bg))
                                    .set_border(Border::new(lg.get_border_width(), rf_border));
                                let rf_hover_style: PaintStyle = style! {
                                    Paint::Background(rf_hov)
                                    Paint::Border(Border::new(lg.get_border_width(), rf_border))
                                }
                                .get_paint();
                                let _: &mut SceneNode = node.set_hover_style(Some(rf_hover_style));
                            }
                            if ref_a11y_changed && let Some(a11y) = node.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_label(next_ref_a11y);
                            }
                            let rf_dirty: u16 = if refresh_disp_changed {
                                DIRTY_LAYOUT | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(refresh_pill, rf_dirty);
                        }
                        if theme_changed && let Some(dnode) = tree.get_node_mut(refresh_dot_node) {
                            let _: &mut PaintStyle = dnode
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(rf_fg));
                            tree.mark_dirty(refresh_dot_node, DIRTY_PAINT);
                        }
                        let refresh_lbl_changed: bool =
                            [refresh_disp_changed, loc_changed, theme_changed]
                                .into_iter()
                                .any(|flag: bool| flag);
                        if refresh_lbl_changed
                            && let Some(tnode) = tree.get_node_mut(refresh_lbl_node)
                        {
                            let next_ref_lbl: &str = if has_pending_refresh {
                                t(cur_loc, I18N_KEY_CHAT_PROMPT_REFRESH_PILL)
                            } else {
                                ""
                            };
                            let txt_changed: bool = !matches!(
                                tnode.get_kind(),
                                NodeKind::Text(cur) if cur.as_str() == next_ref_lbl
                            );
                            if txt_changed {
                                let _: &mut SceneNode =
                                    tnode.set_kind(NodeKind::Text(next_ref_lbl.to_string()));
                            }
                            if theme_changed {
                                let _: &mut TextStyle =
                                    tnode.get_mut_style().get_mut_text().set_color(rf_fg);
                            }
                            let lbl_dirty: u16 = if txt_changed {
                                let dirty_tl: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                                dirty_tl | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(refresh_lbl_node, lbl_dirty);
                        }
                    }
                },
                (),
            );
        })
    });
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            mark_chat_subtree_theme_owned(tree, context_chip_row);
            tree.attach_scope(context_chip_row, ctx_chip_scope);
        },
        (),
    );
    let composer_toolbar_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Wrap(FlexWrap::Wrap)
        Space::Gap(Length::Number(tb_gap))
        Flex::Shrink(FlexFactor::None)
        Width::Min(Length::Number(0.0))
    };
    let composer_toolbar_host: NodeId = view! {
        row {
            style: composer_toolbar_host_style
            role: A11yRole::Group
            a11y_label: t(tb_loc_init, I18N_KEY_CHAT_A11Y_COMPOSER_TOOLBAR).to_string()
            { attach_btn }
            { mic_btn }
            { call_btn }
            { mode_chip }
            { queue_chip }
            { context_chip_row }
            { voice_notice_node }
        }
    };
    ctx_perm_tb.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(composer_toolbar_host, voice_vis_scope);
        },
        (),
    );
    let stick_to_bottom: Rc<Cell<bool>> = Rc::new(Cell::new(true));
    let turn_hold_released: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let has_unread_below_sig: Signal<bool> = Signal::new(false);
    let stick_on_send: Rc<Cell<bool>> = Rc::clone(&stick_to_bottom);
    let hold_rel_on_send: Rc<Cell<bool>> = Rc::clone(&turn_hold_released);
    let st_composer: AgentClientState = state.clone();
    let slash_items_key: Rc<RefCell<Vec<(String, bool)>>> = Rc::clone(&slash_items_ref);
    let build_composer_slot = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let _store: ModelConfigStore = store_sig.get();
        let _thread_model_id: String = st_composer.get_active_thread_model_profile_id().get();
        let _target_snap: ThreadExecutionTarget = active_target_sig.get();
        let _source_snap: ThreadModelSource = st_composer.get_active_thread_model_source().get();
        let _remote_entries: Vec<RemoteModelCatalogEntry> =
            st_composer.get_remote_model_catalog_entries().get();
        let _paired_pcs: Vec<PairedPcProfile> = paired_pcs_sig.get();
        let labels: Vec<String> = st_composer.composer_model_labels();
        let init_idx: usize =
            st_composer.get_selected_model_idx().get_untracked() % labels.len().max(1);
        let expected_pill_label: String = labels[init_idx].clone();
        let st_send: AgentClientState = st_composer.clone();
        let st_stop: AgentClientState = st_composer.clone();
        let stick_send_cb: Rc<Cell<bool>> = Rc::clone(&stick_on_send);
        let hold_rel_send_cb: Rc<Cell<bool>> = Rc::clone(&hold_rel_on_send);
        let comp_loc: AppLocale = locale_sig.get();
        let init_allow_empty: bool = !st_composer
            .get_pending_attachments()
            .try_with_ref_untracked(Vec::is_empty)
            .unwrap_or(true);
        let has_attachments_sig: Signal<bool> = Signal::new(init_allow_empty);
        let att_sync_sig: Signal<Vec<LlmMediaAttachment>> = st_composer.get_pending_attachments();
        let (att_sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let has_att: bool = !att_sync_sig.with_ref(Vec::is_empty);
                let _: bool = has_attachments_sig.set_if_changed(has_att);
            })
        });
        let composer: NodeId = view! {
            EuvChatComposer {
                value: st_composer.get_composer_draft()
                is_streaming: st_composer.get_composer_streaming()
                allow_empty_send: has_attachments_sig
                tokens: live_tok
                placeholder: t(comp_loc, I18N_KEY_COMPOSER_PLACEHOLDER)
                models: labels
                selected_model: st_composer.get_selected_model_idx()
                status_text: filtered_telemetry_sig
                on_send: move |prompt: &str| {
                    stick_send_cb.set(true);
                    hold_rel_send_cb.set(false);
                    let _: bool = plus_menu_open_sig.set_if_changed(false);
                    let _: bool = model_picker_open_sig.set_if_changed(false);
                    let _: bool = has_unread_below_sig.set_if_changed(false);
                    st_send.submit_user_input(prompt);
                }
                on_stop: move || {
                    st_stop.cancel_active_llm_turn();
                }
            }
        };
        let mut ctx_comp: Context = Context::current();
        let (pill_opt, input_opt, prev_key_opt): (
            Option<NodeId>,
            Option<NodeId>,
            Option<EventHandler>,
        ) = ctx_comp.get_scene().with_read(
            |tree: &SceneTree| {
                let pill: Option<NodeId> =
                    find_composer_model_pill(tree, composer, &expected_pill_label);
                let inp: Option<NodeId> = find_composer_text_input(tree, composer);
                let prev_key: Option<EventHandler> = inp.and_then(|iid: NodeId| {
                    tree.get_node(iid).and_then(|node: &SceneNode| {
                        node.get_handlers()
                            .handler_for(&EventKind::KeyDown(KeyCode::Enter, Modifiers::default()))
                    })
                });
                (pill, inp, prev_key)
            },
            (None, None, None),
        );
        if let Some(input_id) = input_opt {
            let st_slash_key: AgentClientState = st_composer.clone();
            let draft_key_sig: Signal<String> = st_composer.get_composer_draft();
            let items_for_key: Rc<RefCell<Vec<(String, bool)>>> = Rc::clone(&slash_items_key);
            let stick_key_send: Rc<Cell<bool>> = Rc::clone(&stick_on_send);
            let hold_key_send: Rc<Cell<bool>> = Rc::clone(&hold_rel_on_send);
            ctx_comp.on_key(input_id, move |ev: &Event| {
                if let EventKind::KeyDown(code, mods) = ev.get_kind() {
                    if matches!(code, KeyCode::Escape | KeyCode::Back)
                        && model_picker_open_sig.get_untracked()
                    {
                        let _: bool = model_picker_open_sig.set_if_changed(false);
                        return;
                    }
                    if matches!(code, KeyCode::Character('v' | 'V'))
                        && (mods.get_meta() || mods.get_ctrl())
                        && !mods.get_alt()
                        && st_slash_key.try_paste_clipboard_media()
                    {
                        ev.prevent_default();
                        return;
                    }
                    let raw_draft: String = draft_key_sig.get_untracked();
                    let trimmed: &str = raw_draft.trim_start();
                    if matches!(code, KeyCode::Enter)
                        && !mods.get_shift()
                        && trimmed.trim().is_empty()
                        && !st_slash_key
                            .get_pending_attachments()
                            .try_with_ref_untracked(Vec::is_empty)
                            .unwrap_or(true)
                    {
                        stick_key_send.set(true);
                        hold_key_send.set(false);
                        let _: bool = plus_menu_open_sig.set_if_changed(false);
                        let _: bool = model_picker_open_sig.set_if_changed(false);
                        let _: bool = has_unread_below_sig.set_if_changed(false);
                        st_slash_key.submit_user_input("");
                        return;
                    }
                    let slash_open: bool = trimmed.starts_with('/')
                        && !trimmed.contains('\n')
                        && !slash_dismissed_sig.get_untracked();
                    let count: usize = items_for_key
                        .try_borrow()
                        .map(|list: Ref<'_, Vec<(String, bool)>>| list.len())
                        .unwrap_or(0);
                    if slash_open && count > 0 {
                        match code {
                            KeyCode::ArrowDown => {
                                let cur: usize = slash_selected_idx.get_untracked();
                                let next: usize = (cur + 1) % count;
                                let _: bool = slash_selected_idx.set_if_changed(next);
                                return;
                            }
                            KeyCode::ArrowUp => {
                                let cur: usize = slash_selected_idx.get_untracked();
                                let next: usize = if cur == 0 { count - 1 } else { cur - 1 };
                                let _: bool = slash_selected_idx.set_if_changed(next);
                                return;
                            }
                            KeyCode::PageDown => {
                                let cur: usize = slash_selected_idx.get_untracked();
                                let next: usize =
                                    cur.saturating_add(CHAT_SLASH_PAGE_STEP).min(count - 1);
                                let _: bool = slash_selected_idx.set_if_changed(next);
                                return;
                            }
                            KeyCode::PageUp => {
                                let cur: usize = slash_selected_idx.get_untracked();
                                let next: usize = cur.saturating_sub(CHAT_SLASH_PAGE_STEP);
                                let _: bool = slash_selected_idx.set_if_changed(next);
                                return;
                            }
                            KeyCode::Escape | KeyCode::Back => {
                                let _: bool = slash_dismissed_sig.set_if_changed(true);
                                return;
                            }
                            KeyCode::Enter
                                if !mods.get_shift()
                                    && !trimmed.chars().any(char::is_whitespace) =>
                            {
                                let idx: usize = slash_selected_idx.get_untracked().min(count - 1);
                                let picked: Option<(String, bool)> =
                                    items_for_key.try_borrow().ok().and_then(
                                        |list: Ref<'_, Vec<(String, bool)>>| list.get(idx).cloned(),
                                    );
                                if let Some((cmd_action, instant_exec)) = picked {
                                    if instant_exec {
                                        let _: bool = draft_key_sig.set(String::new());
                                        st_slash_key.submit_user_input(&cmd_action);
                                    } else {
                                        let _: bool = draft_key_sig.set(format!("{cmd_action} "));
                                        let _: bool = slash_dismissed_sig.set_if_changed(true);
                                    }
                                    return;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                if let Some(prev_handler) = &prev_key_opt
                    && let Ok(mut cb) = prev_handler.try_borrow_mut()
                {
                    (cb)(ev);
                }
            });
        }
        if let Some(pill_id) = pill_opt {
            let st_pill: AgentClientState = st_composer.clone();
            ctx_comp.on_click(pill_id, move |_: &Event| {
                let target_now: ThreadExecutionTarget =
                    st_pill.get_active_thread_target().get_untracked();
                let is_remote_now: bool = target_now.is_remote();
                let live_store: ModelConfigStore = st_pill.get_model_store().get_untracked();
                if !is_remote_now && live_store.get_profiles().is_empty() {
                    let _: bool = plus_menu_open_sig.set_if_changed(false);
                    let _: bool = model_picker_open_sig.set_if_changed(false);
                    st_pill.open_models_settings();
                } else {
                    let next_open: bool = !model_picker_open_sig.get_untracked();
                    if next_open {
                        let _: bool = plus_menu_open_sig.set_if_changed(false);
                        let _: bool = slash_dismissed_sig.set_if_changed(true);
                        let _: bool = st_pill
                            .get_model_picker_search_query()
                            .set_if_changed(String::new());
                        if let ThreadExecutionTarget::RemotePc { ref pc_id, .. } = target_now {
                            st_pill.refresh_remote_models_for_peer(pc_id.as_str(), false);
                        }
                    }
                    let _: bool = model_picker_open_sig.set_if_changed(next_open);
                }
            });
        }
        let focus_nonce_sig: Signal<u64> = st_composer.get_composer_focus_nonce();
        let scene_focus_comp: SceneHandle = ctx_comp.get_scene().clone();
        let (focus_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let nonce: u64 = focus_nonce_sig.get();
                if nonce == 0 {
                    return;
                }
                scene_focus_comp.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(input_id) = find_composer_text_input(tree, composer) {
                            tree.update_focus(Some(input_id));
                        }
                    },
                    (),
                );
            })
        });
        ctx_comp.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(composer, att_sync_scope);
                tree.attach_scope(composer, focus_scope);
            },
            (),
        );
        let draft_sig_btn: Signal<String> = st_composer.get_composer_draft();
        let attach_sig_btn: Signal<Vec<LlmMediaAttachment>> = st_composer.get_pending_attachments();
        let stream_sig_btn: Signal<bool> = st_composer.get_composer_streaming();
        let scene_send_btn: SceneHandle = ctx_comp.get_scene().clone();
        let st_btn_attach_send: AgentClientState = st_composer.clone();
        let stick_btn_send: Rc<Cell<bool>> = Rc::clone(&stick_on_send);
        let hold_btn_send: Rc<Cell<bool>> = Rc::clone(&hold_rel_on_send);
        let wired_send_btn_id: Cell<Option<NodeId>> = Cell::new(None);
        let (send_btn_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let send_gate_memo: Memo<(bool, bool, bool)> = Memo::new(move || {
                let is_streaming_now: bool = stream_sig_btn.get();
                let has_text: bool = !draft_sig_btn.get().trim().is_empty();
                let has_attachments: bool = !attach_sig_btn.with_ref(Vec::is_empty);
                (is_streaming_now, has_text, has_attachments)
            });
            Effect::new(move || {
                let cur_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let (is_streaming_now, has_text, has_attachments): (bool, bool, bool) =
                    send_gate_memo.get();
                let can_send: bool = has_text || has_attachments;
                let cur_pal: ThemePalette = cur_tok.get_palette();
                let cur_geo: ThemeGeometry = cur_tok.get_geometry();
                let primary_surf: SurfaceColors = cur_pal.surface(SurfaceRole::Primary);
                let enabled_bg: Color = primary_surf.get_bg();
                let enabled_fg: Color = primary_surf.get_fg();
                let disabled_bg: Color = cur_pal.get_muted();
                let disabled_fg: Color = cur_pal.get_muted_foreground();
                let disabled_border: Border =
                    Border::new(cur_geo.get_border_width().max(1.0), cur_pal.get_border());
                let no_border: Border = Border::new(0.0, COLOR_TRANSPARENT);
                let icon_fg: Color = if can_send { enabled_fg } else { disabled_fg };
                let st_click_send: AgentClientState = st_btn_attach_send.clone();
                let stick_click: Rc<Cell<bool>> = Rc::clone(&stick_btn_send);
                let hold_click: Rc<Cell<bool>> = Rc::clone(&hold_btn_send);
                scene_send_btn.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(btn_id) =
                            find_composer_send_button(tree, composer, pill_opt, is_streaming_now)
                        {
                            let icon_id_opt: Option<NodeId> = tree.children_iter(btn_id).next();
                            if let Some(btn_node) = tree.get_node_mut(btn_id) {
                                let paint: &mut PaintStyle =
                                    btn_node.get_mut_style().get_mut_paint();
                                if can_send {
                                    let _: &mut PaintStyle = paint
                                        .set_background(Some(enabled_bg))
                                        .set_border(no_border)
                                        .set_opacity(1.0)
                                        .set_cursor(CursorIcon::Pointer)
                                        .set_pointer_events(PointerEvents::Auto);
                                } else {
                                    let _: &mut PaintStyle = paint
                                        .set_background(Some(disabled_bg))
                                        .set_border(disabled_border)
                                        .set_opacity(1.0)
                                        .set_cursor(CursorIcon::NotAllowed)
                                        .set_pointer_events(PointerEvents::Auto);
                                }
                                if let Some(a11y) = btn_node.get_mut_a11y().as_mut() {
                                    let _: &mut A11yProps = a11y.set_disabled(!can_send);
                                }
                                if wired_send_btn_id.get() != Some(btn_id) {
                                    wired_send_btn_id.set(Some(btn_id));
                                    let prev_click: Option<EventHandler> = btn_node
                                        .get_handlers()
                                        .handler_for(&EventKind::Click(Point::default()));
                                    let wrapped: EventHandler =
                                        Rc::new(RefCell::new(move |ev: &Event| {
                                            let cur_draft: String =
                                                st_click_send.get_composer_draft().get_untracked();
                                            let cur_has_att: bool = !st_click_send
                                                .get_pending_attachments()
                                                .try_with_ref_untracked(Vec::is_empty)
                                                .unwrap_or(true);
                                            if cur_draft.trim().is_empty() && cur_has_att {
                                                stick_click.set(true);
                                                hold_click.set(false);
                                                let _: bool =
                                                    plus_menu_open_sig.set_if_changed(false);
                                                let _: bool =
                                                    model_picker_open_sig.set_if_changed(false);
                                                let _: bool =
                                                    has_unread_below_sig.set_if_changed(false);
                                                st_click_send.submit_user_input("");
                                            } else if let Some(prev_h) = &prev_click
                                                && let Ok(mut cb) = prev_h.try_borrow_mut()
                                            {
                                                (cb)(ev);
                                            }
                                        }));
                                    let _: &mut EventHandlers =
                                        btn_node.get_mut_handlers().set_on_click(Some(wrapped));
                                }
                                tree.mark_dirty(btn_id, DIRTY_PAINT);
                            }
                            if let Some(icon_id) = icon_id_opt
                                && let Some(icon_node) = tree.get_node_mut(icon_id)
                            {
                                let painter: CanvasDrawCallback = Rc::new(RefCell::new(
                                    move |bounds: Rect, dl: &mut DisplayList| {
                                        draw_composer_send_arrow(bounds, dl, icon_fg);
                                    },
                                ));
                                let _: &mut SceneNode = icon_node.set_canvas_painter(Some(painter));
                                tree.mark_dirty(icon_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx_comp.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(composer, send_btn_scope);
            },
            (),
        );
        mark_chat_nodes_theme_owned(&[composer]);
        vec![composer]
    };
    let composer_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
    };
    let composer_host: NodeId = view! {
        column {
            style: composer_wrap_style
            bind_children: build_composer_slot
        }
    };
    let compute_dock_pad: fn(bool, UiDensity, bool, f32) -> Edges =
        |compact: bool, density: UiDensity, kb_open: bool, safe_bottom: f32| -> Edges {
            let (lane_pad, _, _): (f32, f32, f32) = chat_density_metrics(density, compact);
            let bottom_pad: f32 = if kb_open {
                CHAT_COMPOSER_DOCK_PAD_BOTTOM_KB_PX
            } else if compact {
                CHAT_COMPOSER_DOCK_PAD_BOTTOM_IDLE_MOBILE_PX
            } else {
                SPACE_SM
            };
            Edges::new(
                CHAT_COMPOSER_DOCK_PAD_TOP_PX,
                lane_pad,
                bottom_pad + safe_bottom.max(0.0),
                lane_pad,
            )
        };
    let bottom_chrome_portal_style: Style = style! {
        Layout::Position(Position::Absolute)
        Space::Inset(Inset::new(None, Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(10.0))
        Paint::Background(pal.get_background())
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME))
        Interact::PointerEvents(PointerEvents::Auto)
        Flex::Shrink(FlexFactor::None)
    };
    let init_kb_h: f32 = kb_h_sig.get_untracked();
    let init_kb_open: bool =
        kb_vis_sig.get_untracked() && init_kb_h > init_safe.get_bottom().max(0.0);
    let dock_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
        Interact::PointerEvents(PointerEvents::Auto)
        Flex::Shrink(FlexFactor::None)
    };
    let dock_top_divider_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(1.0))
        Paint::Background(pal.get_border())
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let dock_inner_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(if is_compact { 4.0 } else { SPACE_XS }))
        Space::Padding(compute_dock_pad(
            is_compact,
            init_prefs.get_density(),
            init_kb_open,
            init_safe.get_bottom().max(0.0),
        ))
        Flex::Shrink(FlexFactor::None)
    };
    let mut reading_lane_node: NodeId = NodeId::default();
    let mut stream_scroll_node: NodeId = NodeId::default();
    let mut stream_inner_node: NodeId = NodeId::default();
    let mut stream_body_node: NodeId = NodeId::default();
    let mut top_safe_spacer: NodeId = NodeId::default();
    let mut bottom_safe_spacer: NodeId = NodeId::default();
    let mut bottom_chrome_portal: NodeId = NodeId::default();
    let mut composer_dock: NodeId = NodeId::default();
    let mut dock_top_divider: NodeId = NodeId::default();
    let mut composer_dock_inner: NodeId = NodeId::default();
    let mut stream_anchor: NodeId = NodeId::default();
    let anchor_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scroll_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let anchor_for_pill: Rc<Cell<NodeId>> = Rc::clone(&anchor_cell);
    let scroll_for_pill: Rc<Cell<NodeId>> = Rc::clone(&scroll_node_cell);
    let jump_scene_for_pill: SceneHandle = Context::current().get_scene().clone();
    let stick_for_pill: Rc<Cell<bool>> = Rc::clone(&stick_to_bottom);
    let hold_rel_for_pill: Rc<Cell<bool>> = Rc::clone(&turn_hold_released);
    let st_jump_pill: AgentClientState = state.clone();
    let jump_pill_ever_shown: Signal<bool> = Signal::new(false);
    let build_jump_latest_pill = move || -> Vec<NodeId> {
        if !jump_pill_ever_shown.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let cur_loc: AppLocale = locale_sig.get();
        let pill_text: String = t(cur_loc, I18N_KEY_CHAT_JUMP_TO_LATEST).to_string();
        let pill_a11y: String = t(cur_loc, I18N_KEY_CHAT_JUMP_TO_LATEST_A11Y).to_string();
        let _st_ref: &AgentClientState = &st_jump_pill;
        let stick_click: Rc<Cell<bool>> = Rc::clone(&stick_for_pill);
        let hold_click: Rc<Cell<bool>> = Rc::clone(&hold_rel_for_pill);
        let anchor_click: Rc<Cell<NodeId>> = Rc::clone(&anchor_for_pill);
        let scroll_click: Rc<Cell<NodeId>> = Rc::clone(&scroll_for_pill);
        let click_scene: SceneHandle = jump_scene_for_pill.clone();
        let pill_bg: Color = lp.get_primary();
        let pill_fg: Color = lp.readable_foreground_with(lp.get_primary_foreground(), pill_bg);
        let pill_style: Style = style! {
            Width::Size(Length::FitContent)
            Height::Size(Length::Number(30.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Padding(Edges::new(0.0, 14.0, 0.0, 14.0))
            Paint::Background(pill_bg)
            Paint::Radius(Length::Number(RADIUS_PILL))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
            Interact::PointerEvents(PointerEvents::Auto)
            Flex::Shrink(FlexFactor::None)
        };
        let label_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(pill_fg)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
            Interact::PointerEvents(PointerEvents::None)
        };
        let wrap_style: Style = style! {
            Width::Size(Length::FitContent)
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Paint::Background(COLOR_TRANSPARENT)
            Flex::Shrink(FlexFactor::None)
        };
        let pill_btn: NodeId = view! {
            row {
                style: pill_style
                role: A11yRole::Button
                a11y_label: pill_a11y
                on_click: move |_: &Event| {
                    stick_click.set(true);
                    hold_click.set(true);
                    let _: bool = has_unread_below_sig.set_if_changed(false);
                    let target_anchor: NodeId = anchor_click.get();
                    let target_scroll: NodeId = scroll_click.get();
                    click_scene.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(snode) = tree.get_node(target_scroll) {
                                let lb: LayoutBox = snode.get_layout_box();
                                let max_y: f32 = (lb.get_content_size().get_height()
                                    - lb.get_bounds().get_height())
                                .max(0.0);
                                tree.set_scroll_offset(target_scroll, Point::new(0.0, max_y));
                            }
                            tree.request_scroll_into_view(target_anchor);
                        },
                        (),
                    );
                    Context::notify_frame_needed();
                }
                text {
                    style: label_style
                    { pill_text }
                }
            }
        };
        let wrap: NodeId = view! {
            row {
                style: wrap_style
                { pill_btn }
            }
        };
        mark_chat_nodes_theme_owned(&[wrap]);
        vec![wrap]
    };
    let init_top_pad: f32 =
        compute_chat_top_chrome_pad(init_vp_chat, init_safe, chat_host_platform);
    let init_sym_pad: f32 = compute_chat_symmetric_chrome_pad(init_vp_chat, init_safe, is_compact);
    let init_has_att_spacer: bool = !pending_attachments_sig.get_untracked().is_empty();
    let init_has_appr_spacer: bool = state
        .get_dynamic_blocks()
        .get_untracked()
        .iter()
        .any(|blk: &DynamicUiBlock| matches!(blk, DynamicUiBlock::ApprovalGate { .. }));
    let init_bottom_spacer_h: f32 = compute_chat_bottom_spacer_height(
        init_sym_pad,
        init_has_vision,
        init_has_att_spacer,
        init_has_appr_spacer,
        0.0,
        init_vp_chat.get_height(),
    );
    let jump_latest_host_style: Style = style! {
        Flex::AlignSelf(AlignSelf::Center)
        Width::Size(Length::FitContent)
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(COLOR_TRANSPARENT)
        Layout::Display(Display::None)
        Flex::Shrink(FlexFactor::None)
    };
    let jump_latest_host: NodeId = view! {
        column {
            style: jump_latest_host_style
            bind_children: build_jump_latest_pill
        }
    };
    let top_spacer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(init_top_pad))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let bottom_spacer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(init_bottom_spacer_h))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let anchor_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(1.0))
        Flex::Shrink(FlexFactor::None)
    };
    let stream_body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(init_msg_gap))
        Flex::Shrink(FlexFactor::None)
    };
    let init_stream_right_pad: f32 = if is_compact {
        init_lane_pad
    } else {
        init_lane_pad.max(DESKTOP_SCROLLBAR_GUTTER_PX)
    };
    let init_stream_left_pad: f32 = if is_compact {
        init_lane_pad
    } else {
        init_stream_right_pad
    };
    let stream_inner_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(init_msg_gap))
        Space::Padding(Edges::new(0.0, init_stream_right_pad, 0.0, init_stream_left_pad))
        Flex::Shrink(FlexFactor::None)
    };
    let stream_scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Space::Margin(Edges::new(0.0, 0.0, init_safe.get_bottom().max(0.0), 0.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Scroll)
    };
    let reading_lane_style: Style = style! {
        Layout::Position(Position::Relative)
        Width::Size(Length::Percent(100.0))
        Width::Max(chat_reading_lane_max_width(init_prefs.get_reading_lane_width()))
        Height::Size(Length::Percent(100.0))
        Space::Padding(Edges::new(
            init_safe.get_top().max(0.0),
            0.0,
            0.0,
            0.0,
        ))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::AlignSelf(AlignSelf::Center)
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
    };
    let recovered_tasks_sig: Signal<Vec<InFlightTaskCheckpoint>> =
        state.get_recovered_interrupted_tasks();
    let st_task_rec: AgentClientState = state.clone();
    let build_task_recovery_banner = move || -> Vec<NodeId> {
        let tasks: Vec<InFlightTaskCheckpoint> = recovered_tasks_sig.get();
        let Some(first) = tasks.first().cloned() else {
            return Vec::new();
        };
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = live_tok.get_palette();
        let lg: ThemeGeometry = live_tok.get_geometry();
        let cur_loc: AppLocale = locale_sig.get();
        let title_str: String = t(cur_loc, I18N_KEY_RECOVERY_CHAT_TITLE).to_string();
        let detail_str: String = t(cur_loc, I18N_KEY_RECOVERY_CHAT_DETAIL).replace(
            CHAT_RECOVERY_TPL_STEPS,
            &first.get_completed_steps().to_string(),
        );
        let prompt_snip: String = take_graphemes(first.get_prompt(), 120).to_string();
        let tid_resume: String = first.get_task_id().clone();
        let tid_dismiss: String = first.get_task_id().clone();
        let st_res: AgentClientState = st_task_rec.clone();
        let st_dis: AgentClientState = st_task_rec.clone();
        let title_st: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_foreground())
        };
        let detail_st: Style = style! {
            Text::Size(Length::Number(11.5))
            Text::Color(lp.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
        };
        let col_st: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(2.0))
        };
        let btn_row_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
        };
        let resume_btn: NodeId = view! {
            EuvButton {
                label: t(cur_loc, I18N_KEY_RECOVERY_BTN_RESUME).to_string()
                tokens: live_tok
                small()
                fill(true)
                on_click: move |_: &Event| {
                    let _: bool = st_res.resume_interrupted_task(&tid_resume);
                }
            }
        };
        let dismiss_btn: NodeId = view! {
            EuvButton {
                label: t(cur_loc, I18N_KEY_RECOVERY_BTN_DISMISS).to_string()
                tokens: live_tok
                outline()
                small()
                fill(true)
                on_click: move |_: &Event| {
                    let _: bool = st_dis.dismiss_interrupted_task(&tid_dismiss);
                }
            }
        };
        let banner_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(8.0, 12.0))
            Paint::Background(ThemeTokens::blend_over(lp.get_warning().with_alpha(26), lp.get_card()))
            Paint::Border(Border::new(lg.get_border_width(), lp.get_warning().with_alpha(130)))
            Paint::Radius(Length::Number(lg.get_radius_md()))
            Flex::Shrink(FlexFactor::None)
        };
        let full_detail: String = if prompt_snip.trim().is_empty() {
            detail_str
        } else {
            format!("{detail_str} — {prompt_snip}")
        };
        let banner: NodeId = view! {
            row {
                style: banner_st
                role: A11yRole::Group
                a11y_label: t(cur_loc, I18N_KEY_CHAT_A11Y_TASK_RECOVERY_BANNER).to_string()
                column {
                    style: col_st
                    text {
                        style: title_st
                        { title_str }
                    }
                    text {
                        style: detail_st
                        { full_detail }
                    }
                }
                row {
                    style: btn_row_st
                    { resume_btn }
                    { dismiss_btn }
                }
            }
        };
        mark_chat_nodes_theme_owned(&[banner]);
        vec![banner]
    };
    let init_has_task_recovery: bool = !recovered_tasks_sig.get_untracked().is_empty();
    let task_recovery_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
        if init_has_task_recovery { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let task_recovery_host: NodeId = view! {
        column {
            style: task_recovery_host_style
            bind_children: build_task_recovery_banner
        }
    };
    let st_approval: AgentClientState = state.clone();
    let build_approval_dock = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let dock_node: NodeId = view! {
            PendingApprovalDock {
                state: st_approval.clone()
                tokens: live_tok
            }
        };
        mark_chat_nodes_theme_owned(&[dock_node]);
        vec![dock_node]
    };
    let dyn_blocks_sig: Signal<Vec<DynamicUiBlock>> = state.get_dynamic_blocks();
    let init_has_approval: bool = dyn_blocks_sig
        .get_untracked()
        .iter()
        .any(|blk: &DynamicUiBlock| matches!(blk, DynamicUiBlock::ApprovalGate { .. }));
    let approval_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::Shrink(FlexFactor::None)
        if init_has_approval { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let approval_dock: NodeId = view! {
        column {
            style: approval_host_style
            bind_children: build_approval_dock
        }
    };
    let chat_mode_sig: Signal<ChatExecutionMode> = state.get_chat_execution_mode();
    let init_mode_active: bool = chat_mode_sig.get_untracked().is_active();
    let st_mode_toggle: AgentClientState = state.clone();
    let st_mode_stop: AgentClientState = state.clone();
    let st_mode_exit: AgentClientState = state.clone();
    let mode_banner_node: NodeId = view! {
        ActiveChatModeBanner {
            mode_sig: chat_mode_sig
            board_sig: state.get_swarm_board_snapshot()
            tokens: tokens
            on_toggle_board: move || st_mode_toggle.toggle_swarm_board()
            on_stop_mode: move || st_mode_stop.stop_active_chat_mode()
            on_exit_plan: move || st_mode_exit.exit_plan_mode()
        }
    };
    let mode_banner_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::new(init_inspector_top, init_lane_pad, 4.0, init_lane_pad))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(pal.get_background())
        Flex::Shrink(FlexFactor::None)
        Height::Min(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        if init_mode_active { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
    };
    let mode_banner_host: NodeId = view! {
        column {
            style: mode_banner_host_style
            { mode_banner_node }
        }
    };
    let panel_style_with_safe: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Space::Padding(Edges::all(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Layout::Overflow(Overflow::Hidden)
        Paint::Background(pal.get_background())
    };
    let root: NodeId = view! {
        column {
            style: panel_style_with_safe
            column {
                node_ref: reading_lane_node
                style: reading_lane_style
                { mode_banner_host }
                scroll {
                    node_ref: stream_scroll_node
                    style: stream_scroll_style
                    role: A11yRole::Group
                    a11y_label: t(chat_init_loc, I18N_KEY_CHAT_A11Y_STREAM_SCROLL).to_string()
                    column {
                        node_ref: stream_inner_node
                        style: stream_inner_style
                        view {
                            node_ref: top_safe_spacer
                            style: top_spacer_style
                            role: A11yRole::Group
                            a11y_label: t(chat_init_loc, I18N_KEY_CHAT_A11Y_TOP_SPACER).to_string()
                        }
                        { task_recovery_host }
                        column {
                            node_ref: stream_body_node
                            style: stream_body_style
                            { messages_host }
                            { streaming_host }
                            view {
                                node_ref: bottom_safe_spacer
                                style: bottom_spacer_style
                                role: A11yRole::Group
                                a11y_label: t(chat_init_loc, I18N_KEY_CHAT_A11Y_BOTTOM_SPACER).to_string()
                            }
                        }
                        column {
                            node_ref: stream_anchor
                            style: anchor_style
                        }
                    }
                }
                { inspector_host }
                { fs_parking_host }
                { slash_host }
                { plus_menu_backdrop }
                { plus_menu_host }
                { model_picker_backdrop }
                { model_picker_host }
                portal {
                    node_ref: bottom_chrome_portal
                    style: bottom_chrome_portal_style
                    { jump_latest_host }
                    column {
                        node_ref: composer_dock
                        style: dock_style
                        role: A11yRole::Group
                        a11y_label: t(chat_init_loc, I18N_KEY_CHAT_A11Y_COMPOSER_DOCK).to_string()
                        view {
                            node_ref: dock_top_divider
                            style: dock_top_divider_style
                        }
                        column {
                            node_ref: composer_dock_inner
                            style: dock_inner_style
                            { approval_dock }
                            { vision_preview_host }
                            { attachments_host }
                            { composer_toolbar_host }
                            { composer_host }
                        }
                    }
                }
            }
        }
    };
    anchor_cell.set(stream_anchor);
    scroll_node_cell.set(stream_scroll_node);
    let mut ctx: Context = Context::current();
    let last_visible_dock_h: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let dynamic_input_focus_nonce: Signal<u64> = state.get_workspace_pointer_down_nonce();
    let dock_h_on_scroll: Rc<Cell<f32>> = Rc::clone(&last_visible_dock_h);
    let st_scroll_chat: AgentClientState = state.clone();
    let scroll_scene_handle: SceneHandle = ctx.get_scene().clone();
    let stick_on_scroll: Rc<Cell<bool>> = Rc::clone(&stick_to_bottom);
    let hold_rel_on_scroll: Rc<Cell<bool>> = Rc::clone(&turn_hold_released);
    ctx.on_scroll(stream_scroll_node, move |ev: &Event| {
        let event_dy: f32 = match ev.get_kind() {
            EventKind::Scroll(delta) => delta.get_y(),
            _ => 0.0,
        };
        let is_streaming_scroll: bool = st_scroll_chat.get_composer_streaming().get_untracked();
        let has_messages_scroll: bool = is_streaming_scroll
            || !st_scroll_chat
                .get_chat_messages()
                .get_untracked()
                .is_empty();
        let unread_thresh_px: f32 =
            resolve_chat_unread_threshold_px(has_unread_below_sig.get_untracked());
        let cached_dock_h: f32 = dock_h_on_scroll.get();
        let (scroll_y, max_scroll_y, focused_input, latest_below_vp): (
            f32,
            f32,
            bool,
            Option<bool>,
        ) = scroll_scene_handle.with_read(
            |tree: &SceneTree| {
                let (sy, max_sy): (f32, f32) = tree
                    .get_node(stream_scroll_node)
                    .map(|n: &SceneNode| {
                        let lb: LayoutBox = n.get_layout_box();
                        let cur_y: f32 = lb.get_scroll_offset().get_y();
                        let max_y: f32 = (lb.get_content_size().get_height()
                            - lb.get_bounds().get_height())
                        .max(0.0);
                        (cur_y, max_y)
                    })
                    .unwrap_or((0.0, 0.0));
                let mut has_focus: bool = false;
                let mut cursor: Option<NodeId> = tree.get_focus().focused_node();
                while let Some(nid) = cursor {
                    if nid == composer_dock {
                        has_focus = true;
                        break;
                    }
                    cursor = tree.get_node(nid).and_then(|n: &SceneNode| n.parent_id());
                }
                let below_vp: Option<bool> = measure_chat_latest_vs_viewport_bottom(
                    tree,
                    (
                        stream_scroll_node,
                        messages_host,
                        streaming_host,
                        composer_dock,
                    ),
                    (cached_dock_h, is_streaming_scroll, 0.0),
                )
                .map(|(latest_y, vis_bottom): (Option<f32>, f32)| {
                    is_latest_chat_message_below_viewport(latest_y, vis_bottom, unread_thresh_px)
                });
                (sy, max_sy, has_focus, below_vp)
            },
            (0.0, 0.0, false, None),
        );
        let next_sticky: bool = update_chat_auto_scroll_stickiness(
            stick_on_scroll.get(),
            scroll_y,
            max_scroll_y,
            event_dy,
        );
        stick_on_scroll.set(next_sticky);
        let can_scroll_down: bool =
            chat_scroll_can_advance_down_with_threshold(scroll_y, max_scroll_y, unread_thresh_px);
        let is_below_viewport: bool = if !has_messages_scroll || !can_scroll_down {
            false
        } else {
            latest_below_vp.unwrap_or(true)
        };
        if !is_below_viewport {
            let _: bool = has_unread_below_sig.set_if_changed(false);
            hold_rel_on_scroll.set(true);
        } else {
            let _: bool = has_unread_below_sig.set_if_changed(true);
            if !next_sticky {
                hold_rel_on_scroll.set(false);
            }
        }
        let kb_open: bool = kb_vis_sig.get_untracked();
        st_scroll_chat.handle_chat_scroll_with_bounds(
            scroll_y,
            max_scroll_y,
            event_dy,
            kb_open,
            focused_input,
        );
    });
    let st_ptt_cancel: AgentClientState = state.clone();
    ctx.on_pointer_cancel(root, move |_: &Event| {
        if st_ptt_cancel.get_voice_is_recording().get_untracked() {
            st_ptt_cancel.stop_voice_recording();
        }
    });
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let handle_prefs: SceneHandle = ctx.get_scene().clone();
    let handle_scroll: SceneHandle = ctx.get_scene().clone();
    let handle_chrome_vis: SceneHandle = ctx.get_scene().clone();
    let handle_optional_hosts: SceneHandle = ctx.get_scene().clone();
    let handle_jump_vis: SceneHandle = ctx.get_scene().clone();
    let handle_slash_sel: SceneHandle = ctx.get_scene().clone();
    let slash_rows_sel: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&slash_row_nodes_ref);
    let slash_scroll_opt: Rc<Cell<Option<NodeId>>> = Rc::clone(&slash_scroll_node_ref);
    let dock_h_for_prefs: Rc<Cell<f32>> = Rc::clone(&last_visible_dock_h);
    let dock_h_for_scroll: Rc<Cell<f32>> = Rc::clone(&last_visible_dock_h);
    let model_idx_sig: Signal<usize> = state.get_selected_model_idx();
    let st_model_watch: AgentClientState = state.clone();
    let st_chrome_guard: AgentClientState = state.clone();
    let voice_rec_sig: Signal<bool> = state.get_voice_is_recording();
    let vision_busy_sig: Signal<bool> = state.get_vision_capture_busy();
    let cam_active_sig: Signal<bool> = state.get_camera_active();
    let scr_active_sig: Signal<bool> = state.get_screen_share_active();
    let chat_overlay_sig: Signal<Vec<OverlayLayer>> = state.get_overlay_stack();
    let chat_webview_sig: Signal<bool> = state.get_dynamic_webview_open();
    let chat_picker_sig: Signal<bool> = state.get_new_chat_target_picker_open();
    let jump_msgs_sig: Signal<Vec<ChatMessageData>> = state.get_chat_messages();
    let jump_stream_sig: Signal<bool> = state.get_composer_streaming();
    let active_thread_stick_sig: Signal<String> = state.get_active_thread_id();
    let pending_scroll_restore_sig: Signal<Option<f32>> = state.get_pending_chat_scroll_restore();
    let handle_scroll_restore: SceneHandle = ctx.get_scene().clone();
    let stick_on_restore: Rc<Cell<bool>> = Rc::clone(&stick_to_bottom);
    let stick_on_thread: Rc<Cell<bool>> = Rc::clone(&stick_to_bottom);
    let hold_rel_on_thread: Rc<Cell<bool>> = Rc::clone(&turn_hold_released);
    let stick_for_auto_scroll: Rc<Cell<bool>> = Rc::clone(&stick_to_bottom);
    let hold_rel_for_auto_scroll: Rc<Cell<bool>> = Rc::clone(&turn_hold_released);
    let prev_chat_chrome_hidden: Cell<bool> = Cell::new(false);
    let prev_remote_bar_vis: Cell<bool> = Cell::new(init_has_remote_bar);
    let prev_chat_overlay: Cell<bool> = Cell::new(false);
    let prev_jump_shown: Cell<bool> = Cell::new(false);
    let layout_resync_sig: Signal<u64> = Signal::new(0);
    let resync_timer_state: Rc<Cell<(u64, u8)>> = Rc::new(Cell::new((0, 0)));
    let applied_metrics: Rc<Cell<(f32, f32, f32, f32)>> = Rc::new(Cell::new((0.0, 0.0, 0.0, 0.0)));
    let resync_nodes: [NodeId; 6] = [
        mode_banner_host,
        inspector_host,
        composer_dock,
        stream_scroll_node,
        messages_host,
        streaming_host,
    ];
    let ctx_resync_collapse: Context = ctx.clone();
    let timer_resync_collapse: Rc<Cell<(u64, u8)>> = Rc::clone(&resync_timer_state);
    let metrics_collapse: Rc<Cell<(f32, f32, f32, f32)>> = Rc::clone(&applied_metrics);
    let exp_groups_resync_sig: Signal<BTreeSet<String>> = state.get_expanded_call_group_ids();
    let exp_calls_resync_sig: Signal<BTreeSet<String>> = state.get_expanded_call_ids();
    let exp_reasonings_resync_sig: Signal<BTreeSet<String>> = expanded_reasonings_sig;
    let ptr_down_resync_sig: Signal<u64> = state.get_workspace_pointer_down_nonce();
    let handle_fs_park_cleanup: SceneHandle = ctx.get_scene().clone();
    let fs_global_active_sig: Signal<bool> = EuvFullscreenContext::use_active();
    let dock_h_for_jump: Rc<Cell<f32>> = Rc::clone(&last_visible_dock_h);
    let ctx_resync_cleanup: Context = ctx.clone();
    let timer_resync_cleanup: Rc<Cell<(u64, u8)>> = Rc::clone(&resync_timer_state);
    let ctx_resync_prefs: Context = ctx.clone();
    let timer_resync_prefs: Rc<Cell<(u64, u8)>> = Rc::clone(&resync_timer_state);
    let metrics_prefs: Rc<Cell<(f32, f32, f32, f32)>> = Rc::clone(&applied_metrics);
    let prev_prefs_resync: Cell<u64> = Cell::new(0);
    let prev_jump_resync: Cell<u64> = Cell::new(0);
    let ctx_resync_scroll: Context = ctx.clone();
    let timer_resync_scroll: Rc<Cell<(u64, u8)>> = Rc::clone(&resync_timer_state);
    let metrics_scroll: Rc<Cell<(f32, f32, f32, f32)>> = Rc::clone(&applied_metrics);
    let prev_scroll_resync: Cell<u64> = Cell::new(0);
    let prev_scroll_content_key: Cell<ChatScrollContentKey> =
        Cell::new((0, 0, 0, false, 0, 0, 0, 0, 0, 0));
    let scroll_content_initialized: Cell<bool> = Cell::new(false);
    let bottom_portal_transparent: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let bottom_portal_restore_tid: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let bottom_portal_restore_cleanup: Rc<Cell<u64>> = Rc::clone(&bottom_portal_restore_tid);
    let ctx_portal_cleanup: Context = ctx.clone();
    let bottom_portal_trans_jump: Rc<Cell<bool>> = Rc::clone(&bottom_portal_transparent);
    let bottom_portal_restore_jump: Rc<Cell<u64>> = Rc::clone(&bottom_portal_restore_tid);
    let ctx_portal_jump: Context = ctx.clone();
    let bottom_portal_trans_chrome: Rc<Cell<bool>> = Rc::clone(&bottom_portal_transparent);
    let bottom_portal_restore_chrome: Rc<Cell<u64>> = Rc::clone(&bottom_portal_restore_tid);
    let ctx_portal_chrome: Context = ctx.clone();
    let bottom_portal_trans_theme: Rc<Cell<bool>> = Rc::clone(&bottom_portal_transparent);
    let prev_collapse_key: Cell<(usize, usize, usize)> = Cell::new((0, 0, 0));
    let (panel_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        ReactiveRuntime::on_cleanup(move || {
            let (pending, _): (u64, u8) = timer_resync_cleanup.replace((0, 0));
            ctx_resync_cleanup.cancel_timeout(pending);
            let restore_tid: u64 = bottom_portal_restore_cleanup.replace(0);
            ctx_portal_cleanup.cancel_timeout(restore_tid);
        });
        let _: Effect = Effect::new(move || {
            let groups_len: usize = exp_groups_resync_sig.with_ref(BTreeSet::len);
            let calls_len: usize = exp_calls_resync_sig.with_ref(BTreeSet::len);
            let reasonings_len: usize = exp_reasonings_resync_sig.with_ref(BTreeSet::len);
            let _ptr_nonce: u64 = ptr_down_resync_sig.get();
            let cur_collapse: (usize, usize, usize) = (groups_len, calls_len, reasonings_len);
            let collapse_changed: bool = prev_collapse_key.replace(cur_collapse) != cur_collapse;
            if has_unread_below_sig.get_untracked() {
                let tick_budget: u8 = if collapse_changed {
                    CHAT_LAYOUT_RESYNC_MAX_TICKS
                } else {
                    CHAT_LAYOUT_RESYNC_POINTER_TICKS
                };
                schedule_chat_layout_resync(
                    &ctx_resync_collapse,
                    &timer_resync_collapse,
                    &metrics_collapse,
                    resync_nodes,
                    (layout_resync_sig, has_unread_below_sig, jump_stream_sig),
                    tick_budget,
                );
            }
        });
        let _: Effect = Effect::new(move || {
            if !fs_global_active_sig.get() {
                handle_fs_park_cleanup.replace_children_safe(fs_parking_host, Vec::new());
            }
        });
        let _: Effect = Effect::new(move || {
            let Some(target_y) = pending_scroll_restore_sig.get() else {
                return;
            };
            let clamped_y: f32 = if target_y.is_finite() {
                target_y.max(0.0)
            } else {
                0.0
            };
            let _: bool = pending_scroll_restore_sig.set_if_changed(None);
            if clamped_y > 0.0 {
                stick_on_restore.set(false);
            }
            handle_scroll_restore.with_write(
                |tree: &mut SceneTree| {
                    tree.set_scroll_offset(stream_scroll_node, Point::new(0.0, clamped_y));
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let _tid: String = active_thread_stick_sig.get();
            stick_on_thread.set(true);
            hold_rel_on_thread.set(false);
            let _: bool = has_unread_below_sig.set_if_changed(false);
            let _: bool = visible_window_sig.set_if_changed(CHAT_MESSAGE_WINDOW_INITIAL);
            let _: bool = plus_menu_open_sig.set_if_changed(false);
            let _: bool = model_picker_open_sig.set_if_changed(false);
        });
        let st_jump_motion: AgentClientState = state.clone();
        let _: Effect = Effect::new(move || {
            let has_overlay: bool = chat_overlay_sig.with_ref(|layers: &Vec<OverlayLayer>| {
                layers
                    .iter()
                    .any(|layer: &OverlayLayer| is_compact || *layer != OverlayLayer::CodeViewer)
            }) || chat_webview_sig.get()
                || chat_picker_sig.get();
            let is_streaming_jump: bool = jump_stream_sig.get();
            let has_messages_jump: bool = if is_streaming_jump {
                true
            } else {
                jump_msgs_sig.with_ref(|msgs: &Vec<ChatMessageData>| !msgs.is_empty())
            };
            let unread_now: bool = has_unread_below_sig.get();
            let show_jump: bool = has_messages_jump && unread_now && !has_overlay;
            let _vp_jump: Size = vp_sig_chat.get();
            let _jump_resync_tick: u64 = layout_resync_sig.get();
            let _from_jump_resync: bool =
                prev_jump_resync.replace(_jump_resync_tick) != _jump_resync_tick;
            let _safe: SafeAreaInsets = safe_sig.get();
            let hidden_now: bool = chrome_hidden_sig.get();
            let jump_pad: Edges = if hidden_now {
                Edges::new(0.0, 0.0, 12.0, 0.0)
            } else {
                Edges::all(0.0)
            };
            let reduced_jump: bool = is_app_reduced_motion(&st_jump_motion);
            let mut clear_stale_unread: bool = !has_messages_jump && unread_now;
            let mut effective_show_out: bool = false;
            let jump_unread_thresh_px: f32 = resolve_chat_unread_threshold_px(unread_now);
            let jump_cached_dock_h: f32 = dock_h_for_jump.get();
            handle_jump_vis.with_write(
                |tree: &mut SceneTree| {
                    let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let effective_show: bool = if show_jump {
                        let (live_can_scroll_down, scroll_dirty, has_valid_bounds): (
                            bool,
                            bool,
                            bool,
                        ) = tree
                            .get_node(stream_scroll_node)
                            .map(|n: &SceneNode| {
                                let lb: LayoutBox = n.get_layout_box();
                                let vp_h: f32 = lb.get_bounds().get_height();
                                let max_sy: f32 =
                                    (lb.get_content_size().get_height() - vp_h).max(0.0);
                                (
                                    chat_scroll_can_advance_down_with_threshold(
                                        lb.get_scroll_offset().get_y(),
                                        max_sy,
                                        jump_unread_thresh_px,
                                    ),
                                    n.get_dirty().intersects(dirty_sub),
                                    vp_h > 1.0,
                                )
                            })
                            .unwrap_or((false, false, false));
                        let latest_below_vp: Option<bool> = measure_chat_latest_vs_viewport_bottom(
                            tree,
                            (
                                stream_scroll_node,
                                messages_host,
                                streaming_host,
                                composer_dock,
                            ),
                            (jump_cached_dock_h, is_streaming_jump, 0.0),
                        )
                        .map(
                            |(latest_y, vis_bottom): (Option<f32>, f32)| {
                                is_latest_chat_message_below_viewport(
                                    latest_y,
                                    vis_bottom,
                                    jump_unread_thresh_px,
                                )
                            },
                        );
                        if has_valid_bounds
                            && !scroll_dirty
                            && (!live_can_scroll_down || latest_below_vp == Some(false))
                        {
                            clear_stale_unread = true;
                            false
                        } else {
                            true
                        }
                    } else {
                        false
                    };
                    effective_show_out = effective_show;
                    let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                    if let Some(node) = tree.get_node_mut(jump_latest_host) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != jump_pad {
                            let _: &mut LayoutStyle = layout.set_padding(jump_pad);
                            tree.mark_dirty(jump_latest_host, dirty_all);
                            tree.mark_dirty(bottom_chrome_portal, dirty_all);
                        }
                    }
                    let was_shown: bool = prev_jump_shown.replace(effective_show);
                    if effective_show != was_shown {
                        let prev_rtid: u64 = bottom_portal_restore_jump.replace(0);
                        if prev_rtid != 0 {
                            ctx_portal_jump.cancel_timeout(prev_rtid);
                        }
                        if effective_show {
                            bottom_portal_trans_jump.set(true);
                            if let Some(pnode) = tree.get_node_mut(bottom_chrome_portal) {
                                let _: &mut PaintStyle = pnode
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(COLOR_TRANSPARENT));
                            }
                            animate_reveal_section(tree, jump_latest_host, reduced_jump);
                        } else {
                            animate_reveal_exit(tree, jump_latest_host, reduced_jump);
                            if !hidden_now {
                                if reduced_jump {
                                    bottom_portal_trans_jump.set(false);
                                    let bg_now: Color = UiThemeState::live_tokens_untracked(tokens)
                                        .get_palette()
                                        .get_background();
                                    if let Some(pnode) = tree.get_node_mut(bottom_chrome_portal) {
                                        let _: &mut PaintStyle = pnode
                                            .get_mut_style()
                                            .get_mut_paint()
                                            .set_background(Some(bg_now));
                                    }
                                } else {
                                    let scene_restore: SceneHandle = handle_jump_vis.clone();
                                    let trans_restore: Rc<Cell<bool>> =
                                        Rc::clone(&bottom_portal_trans_jump);
                                    let tid_restore: Rc<Cell<u64>> =
                                        Rc::clone(&bottom_portal_restore_jump);
                                    let hidden_sig_restore: Signal<bool> = chrome_hidden_sig;
                                    let next_rtid: u64 = ctx_portal_jump.schedule_timeout(
                                        CHAT_BOTTOM_PORTAL_RESTORE_DELAY_MS,
                                        move || {
                                            tid_restore.set(0);
                                            if hidden_sig_restore.get_untracked() {
                                                return;
                                            }
                                            scene_restore.with_write(
                                                |t_ref: &mut SceneTree| {
                                                    if !is_node_displayed(t_ref, jump_latest_host)
                                                        && is_node_displayed(t_ref, composer_dock)
                                                    {
                                                        trans_restore.set(false);
                                                        let bg_now: Color =
                                                            UiThemeState::live_tokens_untracked(
                                                                tokens,
                                                            )
                                                            .get_palette()
                                                            .get_background();
                                                        if let Some(pnode) =
                                                            t_ref.get_node_mut(bottom_chrome_portal)
                                                        {
                                                            let _: &mut PaintStyle = pnode
                                                                .get_mut_style()
                                                                .get_mut_paint()
                                                                .set_background(Some(bg_now));
                                                            t_ref.mark_dirty(
                                                                bottom_chrome_portal,
                                                                DIRTY_PAINT,
                                                            );
                                                        }
                                                    }
                                                },
                                                (),
                                            );
                                        },
                                    );
                                    bottom_portal_restore_jump.set(next_rtid);
                                }
                            }
                        }
                        tree.mark_dirty(bottom_chrome_portal, dirty_all);
                    }
                },
                (),
            );
            if effective_show_out {
                let _: bool = jump_pill_ever_shown.set_if_changed(true);
            }
            if clear_stale_unread {
                let _: bool = has_unread_below_sig.set_if_changed(false);
            }
        });
        let _: Effect = Effect::new(move || {
            let sel_idx: usize = slash_selected_idx.get();
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let accent_col: Color = live_tok.get_palette().get_accent();
            let rows_snapshot: Vec<NodeId> = slash_rows_sel
                .try_borrow()
                .map(|rows: Ref<'_, Vec<NodeId>>| rows.clone())
                .unwrap_or_default();
            if rows_snapshot.is_empty() {
                return;
            }
            let clamped: usize = sel_idx.min(rows_snapshot.len() - 1);
            handle_slash_sel.with_write(
                |tree: &mut SceneTree| {
                    for (idx, row_id) in rows_snapshot.iter().copied().enumerate() {
                        let target_bg: Color = if idx == clamped {
                            accent_col
                        } else {
                            COLOR_TRANSPARENT
                        };
                        if let Some(node) = tree.get_node_mut(row_id) {
                            let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
                            if paint.background_color() != Some(target_bg) {
                                let _: &mut PaintStyle = paint.set_background(Some(target_bg));
                                tree.mark_dirty(row_id, DIRTY_PAINT);
                            }
                        }
                    }
                    if let Some(&target_row) = rows_snapshot.get(clamped) {
                        tree.request_scroll_into_view(target_row);
                    }
                },
                (),
            );
        });
        let prev_popover_open: Cell<bool> = Cell::new(init_popover_open);
        let prev_slash_portal_open: Cell<bool> = Cell::new(false);
        let prev_plus_portal_open: Cell<bool> = Cell::new(false);
        let prev_model_portal_open: Cell<bool> = Cell::new(false);
        let st_opt_hosts: AgentClientState = state.clone();
        let _: Effect = Effect::new(move || {
            let has_approval: bool = dyn_blocks_sig
                .get()
                .iter()
                .any(|blk: &DynamicUiBlock| matches!(blk, DynamicUiBlock::ApprovalGate { .. }));
            let has_slash_draft: bool = draft_sig
                .with(|d: &String| {
                    let tr: &str = d.trim_start();
                    tr.starts_with('/') && !tr.contains('\n')
                })
                .unwrap_or(false);
            let has_slash: bool =
                has_slash_draft && !slash_dismissed_sig.get() && slash_has_matches_sig.get();
            let has_vision: bool = cam_active_sig.get() || scr_active_sig.get();
            let has_plus_menu: bool = plus_menu_open_sig.get();
            let has_model_picker: bool = model_picker_open_sig.get() && !has_slash;
            if has_plus_menu {
                let _: bool = plus_menu_ever_opened.set_if_changed(true);
            }
            if has_model_picker {
                let _: bool = model_picker_ever_opened.set_if_changed(true);
            }
            if has_slash && model_picker_open_sig.get_untracked() {
                let _: bool = model_picker_open_sig.set_if_changed(false);
            }
            let has_floating_portal: bool = has_slash || has_plus_menu;
            let (live_vp, live_safe, live_kb_h): (Size, SafeAreaInsets, f32) =
                if has_floating_portal || has_model_picker {
                    let _kb_vis_opt: bool = kb_vis_sig.get();
                    let _resync_opt: u64 = layout_resync_sig.get();
                    if has_model_picker {
                        let _store_len_opt: usize = store_sig
                            .with_ref(|store: &ModelConfigStore| store.get_profiles().len());
                    }
                    (vp_sig.get(), safe_sig.get(), kb_h_sig.get())
                } else {
                    (
                        vp_sig.get_untracked(),
                        safe_sig.get_untracked(),
                        kb_h_sig.get_untracked(),
                    )
                };
            let slash_changed: bool = prev_slash_portal_open.replace(has_slash) != has_slash;
            let plus_changed: bool = prev_plus_portal_open.replace(has_plus_menu) != has_plus_menu;
            let model_changed: bool =
                prev_model_portal_open.replace(has_model_picker) != has_model_picker;
            let slash_just_opened: bool = has_slash && slash_changed;
            let slash_cap_h: f32 = if is_compact {
                CHAT_SLASH_POPOVER_MAX_H_MOBILE_PX
            } else {
                CHAT_SLASH_POPOVER_MAX_H_DESKTOP_PX
            };
            let model_picker_cap_h: f32 = if is_compact {
                CHAT_MODEL_PICKER_MAX_H_MOBILE_PX
            } else {
                CHAT_MODEL_PICKER_MAX_H_DESKTOP_PX
            };
            let has_attachments: bool = !pending_attachments_sig.get().is_empty();
            let has_recovery: bool = !recovered_tasks_sig.get().is_empty();
            let active_tab_opt: Option<ChatInspectorTab> = inspector_tab_sig.get();
            if let Some(tab) = active_tab_opt {
                let _: bool = rendered_inspector_tab_sig.set_if_changed(Some(tab));
            }
            let has_popover: bool = active_tab_opt.is_some();
            let popover_changed: bool = prev_popover_open.replace(has_popover) != has_popover;
            let reduced_opt: bool = is_app_reduced_motion(&st_opt_hosts);
            let has_remote_bar: bool = matches!(
                active_target_sig.get(),
                ThreadExecutionTarget::RemotePc { .. }
            );
            handle_optional_hosts.with_write(
                |tree: &mut SceneTree| {
                    let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
                    let mut dock_changed: bool = false;
                    let mut stream_changed: bool = false;
                    for (nid, show, is_dock_child) in [
                        (approval_dock, has_approval, true),
                        (vision_preview_host, has_vision, true),
                        (attachments_host, has_attachments, true),
                        (task_recovery_host, has_recovery, false),
                    ] {
                        let disp: Display = if show { Display::Flex } else { Display::None };
                        if let Some(node) = tree.get_node_mut(nid) {
                            let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                            if layout.get_display() != disp {
                                let _: &mut LayoutStyle = layout.set_display(disp);
                                tree.mark_dirty(nid, dirty_all);
                                if is_dock_child {
                                    dock_changed = true;
                                } else {
                                    stream_changed = true;
                                }
                            }
                        }
                    }
                    for (bd_id, bd_open) in [
                        (plus_menu_backdrop, has_plus_menu),
                        (model_picker_backdrop, has_model_picker),
                    ] {
                        if let Some(bd_node) = tree.get_node_mut(bd_id) {
                            let bd_disp: Display = if bd_open {
                                Display::Flex
                            } else {
                                Display::None
                            };
                            let bd_pe: PointerEvents = if bd_open {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            };
                            let st_bd: &mut Style = bd_node.get_mut_style();
                            if st_bd.get_layout().get_display() != bd_disp
                                || st_bd.get_paint().get_pointer_events() != bd_pe
                            {
                                let _: &mut LayoutStyle =
                                    st_bd.get_mut_layout().set_display(bd_disp);
                                let _: &mut PaintStyle =
                                    st_bd.get_mut_paint().set_pointer_events(bd_pe);
                                tree.mark_dirty(bd_id, dirty_all);
                            }
                        }
                        if !bd_open {
                            tree.clear_subtree_hover(bd_id);
                        }
                    }
                    for (portal_id, show_portal, portal_changed, match_dock_w, cap_h) in [
                        (
                            slash_host,
                            has_slash,
                            slash_changed,
                            true,
                            Some(slash_cap_h),
                        ),
                        (plus_menu_host, has_plus_menu, plus_changed, false, None),
                        (
                            model_picker_host,
                            has_model_picker,
                            model_changed,
                            is_compact,
                            Some(model_picker_cap_h),
                        ),
                    ] {
                        let mut focus_portal: Option<NodeId> = None;
                        if show_portal {
                            position_composer_floating_portal(
                                tree,
                                (composer_dock, portal_id),
                                (live_vp, live_safe, chat_host_platform, live_kb_h),
                                (match_dock_w, cap_h),
                            );
                            if portal_id == slash_host
                                && slash_just_opened
                                && let Some(scroll_id) = slash_scroll_opt.get()
                            {
                                tree.set_scroll_offset(scroll_id, Point::new(0.0, 0.0));
                            }
                            if portal_changed {
                                animate_floating_portal_popover(
                                    tree,
                                    portal_id,
                                    true,
                                    MOTION_POPOVER_BOTTOM_OFFSET_Y_PX,
                                    reduced_opt,
                                );
                                if portal_id == plus_menu_host || portal_id == model_picker_host {
                                    if let Some(node) = tree.get_node_mut(portal_id) {
                                        let _: &mut InteractionState =
                                            node.get_mut_interaction().set_focusable(true);
                                    }
                                    focus_portal = Some(portal_id);
                                }
                            } else if let Some(node) = tree.get_node_mut(portal_id) {
                                let st_mut: &mut Style = node.get_mut_style();
                                if st_mut.get_layout().get_display() != Display::Flex
                                    || st_mut.get_paint().get_pointer_events()
                                        != PointerEvents::Auto
                                {
                                    let _: &mut LayoutStyle =
                                        st_mut.get_mut_layout().set_display(Display::Flex);
                                    let _: &mut PaintStyle = st_mut
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::Auto);
                                    tree.mark_dirty(portal_id, dirty_all);
                                }
                            }
                        } else if portal_changed {
                            animate_floating_portal_popover(
                                tree,
                                portal_id,
                                false,
                                MOTION_POPOVER_BOTTOM_OFFSET_Y_PX,
                                reduced_opt,
                            );
                        }
                        if let Some(focus_target) = focus_portal {
                            let _: Vec<(EventHandler, Event)> =
                                tree.update_focus(Some(focus_target));
                        }
                    }
                    if dock_changed {
                        tree.mark_dirty(composer_dock, dirty_all);
                        tree.mark_dirty(bottom_chrome_portal, dirty_all);
                    }
                    if stream_changed {
                        tree.mark_dirty(stream_inner_node, dirty_all);
                    }
                    if let Some(node) = tree.get_node_mut(inspector_strip_host) {
                        let strip_disp: Display = if has_remote_bar {
                            Display::Flex
                        } else {
                            Display::None
                        };
                        let strip_pe: PointerEvents = if has_remote_bar {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        };
                        let st_mut: &mut Style = node.get_mut_style();
                        if st_mut.get_layout().get_display() != strip_disp
                            || st_mut.get_paint().get_pointer_events() != strip_pe
                        {
                            let _: &mut LayoutStyle =
                                st_mut.get_mut_layout().set_display(strip_disp);
                            let _: &mut PaintStyle =
                                st_mut.get_mut_paint().set_pointer_events(strip_pe);
                            tree.mark_dirty(inspector_strip_host, dirty_all);
                            tree.mark_dirty(inspector_host, dirty_all);
                        }
                    }
                    let has_inspector_content: bool = has_remote_bar || has_popover;
                    if popover_changed {
                        animate_top_inspector_popover(
                            tree,
                            inspector_host,
                            inspector_popover_host,
                            has_popover,
                            has_remote_bar,
                            reduced_opt,
                        );
                    } else if let Some(node) = tree.get_node_mut(inspector_host)
                        && has_inspector_content
                    {
                        let st_mut: &mut Style = node.get_mut_style();
                        if st_mut.get_layout().get_display() != Display::Flex
                            || st_mut.get_paint().get_pointer_events() != PointerEvents::Auto
                        {
                            let _: &mut LayoutStyle =
                                st_mut.get_mut_layout().set_display(Display::Flex);
                            let _: &mut PaintStyle = st_mut
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::Auto)
                                .set_opacity(1.0);
                            tree.mark_dirty(inspector_host, dirty_all);
                        }
                    } else if !has_inspector_content
                        && !tree.has_active_transitions()
                        && let Some(node) = tree.get_node_mut(inspector_host)
                    {
                        let st_mut: &mut Style = node.get_mut_style();
                        if st_mut.get_layout().get_display() != Display::None
                            || st_mut.get_paint().get_pointer_events() != PointerEvents::None
                        {
                            let _: &mut LayoutStyle =
                                st_mut.get_mut_layout().set_display(Display::None);
                            let _: &mut PaintStyle = st_mut
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::None);
                            tree.mark_dirty(inspector_host, dirty_all);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let kb_open: bool = kb_vis_sig.get();
            let _kb_h_vis: f32 = kb_h_sig.get();
            let _focus_tick: u64 = dynamic_input_focus_nonce.get();
            let is_live: bool = streaming_sig.get();
            let is_rec: bool = voice_rec_sig.get();
            let is_vis: bool =
                vision_busy_sig.get() || cam_active_sig.get() || scr_active_sig.get();
            let has_approval: bool = dyn_blocks_sig
                .get()
                .iter()
                .any(|blk: &DynamicUiBlock| matches!(blk, DynamicUiBlock::ApprovalGate { .. }));
            let has_inspector_drawer: bool = inspector_tab_sig.get().is_some();
            let has_remote_bar_vis: bool = matches!(
                active_target_sig.get(),
                ThreadExecutionTarget::RemotePc { .. }
            );
            let has_plus_open: bool = plus_menu_open_sig.get();
            let has_model_picker_open: bool = model_picker_open_sig.get();
            let allow_hide: bool = st_chrome_guard.active_device_platform().is_mobile()
                && prefs_sig.get().get_auto_hide_chrome_on_scroll();
            let keep_visible: bool = [
                kb_open,
                is_live,
                is_rec,
                is_vis,
                has_approval,
                has_inspector_drawer,
                has_plus_open,
                has_model_picker_open,
                !allow_hide,
            ]
            .into_iter()
            .any(|flag: bool| flag);
            if keep_visible {
                st_chrome_guard.reveal_chrome();
            }
            let has_overlay: bool = chat_overlay_sig
                .get()
                .iter()
                .any(|layer: &OverlayLayer| is_compact || *layer != OverlayLayer::CodeViewer)
                || chat_webview_sig.get()
                || chat_picker_sig.get();
            if has_overlay {
                let _: bool = plus_menu_open_sig.set_if_changed(false);
                let _: bool = model_picker_open_sig.set_if_changed(false);
            }
            let hidden_now: bool = has_overlay || (chrome_hidden_sig.get() && !keep_visible);
            let prev_overlay: bool = prev_chat_overlay.replace(has_overlay);
            let prev_hidden: bool = prev_chat_chrome_hidden.replace(hidden_now);
            let prev_remote: bool = prev_remote_bar_vis.replace(has_remote_bar_vis);
            let overlay_edge: bool = has_overlay || prev_overlay;
            let snap_now: bool = overlay_edge || is_app_reduced_motion(&st_chrome_guard);
            let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
            handle_chrome_vis.with_write(
                |tree: &mut SceneTree| {
                    if has_overlay && !prev_overlay {
                        animate_chrome_bar_visibility(
                            tree,
                            inspector_host,
                            true,
                            -MOTION_CHROME_TOP_FALLBACK_Y_PX,
                            true,
                        );
                        if let Some(node) = tree.get_node_mut(inspector_popover_host) {
                            let st_mut: &mut Style = node.get_mut_style();
                            let _: &mut LayoutStyle =
                                st_mut.get_mut_layout().set_display(Display::None);
                            let _: &mut PaintStyle = st_mut
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::None);
                            tree.mark_dirty(inspector_popover_host, dirty_all);
                        }
                    } else if prev_overlay && !has_overlay {
                        if has_remote_bar_vis || has_inspector_drawer {
                            animate_chrome_bar_visibility(
                                tree,
                                inspector_host,
                                false,
                                -MOTION_CHROME_TOP_FALLBACK_Y_PX,
                                true,
                            );
                        }
                        if has_inspector_drawer {
                            if let Some(node) = tree.get_node_mut(inspector_popover_host) {
                                let st_mut: &mut Style = node.get_mut_style();
                                let _: &mut LayoutStyle =
                                    st_mut.get_mut_layout().set_display(Display::Flex);
                                let _: &mut PaintStyle = st_mut
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto);
                            }
                            snap_node_motion_rest(tree, inspector_popover_host);
                            tree.mark_dirty(inspector_popover_host, dirty_all);
                        }
                    } else if !has_overlay
                        && prev_hidden != hidden_now
                        && (has_remote_bar_vis || has_inspector_drawer)
                    {
                        animate_chrome_bar_visibility(
                            tree,
                            inspector_host,
                            hidden_now,
                            -MOTION_CHROME_TOP_FALLBACK_Y_PX,
                            snap_now,
                        );
                    } else if !has_overlay
                        && !hidden_now
                        && prev_remote != has_remote_bar_vis
                        && !has_inspector_drawer
                    {
                        animate_chrome_bar_visibility(
                            tree,
                            inspector_host,
                            !has_remote_bar_vis,
                            -MOTION_CHROME_TOP_FALLBACK_Y_PX,
                            snap_now,
                        );
                    }
                    if prev_hidden != hidden_now {
                        let prev_rtid: u64 = bottom_portal_restore_chrome.replace(0);
                        if prev_rtid != 0 {
                            ctx_portal_chrome.cancel_timeout(prev_rtid);
                        }
                        if hidden_now {
                            bottom_portal_trans_chrome.set(true);
                            if let Some(pnode) = tree.get_node_mut(bottom_chrome_portal) {
                                let _: &mut PaintStyle = pnode
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(COLOR_TRANSPARENT));
                                tree.mark_dirty(bottom_chrome_portal, DIRTY_PAINT);
                            }
                        } else if !is_node_displayed(tree, jump_latest_host) {
                            bottom_portal_trans_chrome.set(false);
                            let bg_now: Color = UiThemeState::live_tokens_untracked(tokens)
                                .get_palette()
                                .get_background();
                            if let Some(pnode) = tree.get_node_mut(bottom_chrome_portal) {
                                let _: &mut PaintStyle = pnode
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg_now));
                                tree.mark_dirty(bottom_chrome_portal, DIRTY_PAINT);
                            }
                        }
                        animate_chrome_bar_visibility(
                            tree,
                            composer_dock,
                            hidden_now,
                            MOTION_CHROME_BOTTOM_FALLBACK_Y_PX,
                            snap_now,
                        );
                    }
                    let hide_bottom_for_dyn_input: bool =
                        kb_open && is_dynamic_stream_input_focused(tree, stream_scroll_node);
                    let target_portal_disp: Display = if hide_bottom_for_dyn_input {
                        Display::None
                    } else {
                        Display::Flex
                    };
                    let target_portal_pe: PointerEvents = if hide_bottom_for_dyn_input {
                        PointerEvents::None
                    } else {
                        PointerEvents::Auto
                    };
                    if let Some(node) = tree.get_node_mut(bottom_chrome_portal) {
                        let st_mut: &mut Style = node.get_mut_style();
                        if st_mut.get_layout().get_display() != target_portal_disp
                            || st_mut.get_paint().get_pointer_events() != target_portal_pe
                        {
                            let _: &mut LayoutStyle =
                                st_mut.get_mut_layout().set_display(target_portal_disp);
                            let _: &mut PaintStyle =
                                st_mut.get_mut_paint().set_pointer_events(target_portal_pe);
                            tree.mark_dirty(bottom_chrome_portal, dirty_all);
                        }
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let live_pal: ThemePalette = live_tok.get_palette();
            let bg: Color = live_pal.get_background();
            let border_col: Color = live_pal.get_border();
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    UiThemeState::mark_owned(
                        tree,
                        &[
                            root,
                            inspector_strip_host,
                            bottom_chrome_portal,
                            composer_dock,
                            dock_top_divider,
                        ],
                    );
                    if !bottom_portal_trans_theme.get()
                        && let Some(node) = tree.get_node_mut(bottom_chrome_portal)
                    {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(bg));
                        tree.mark_dirty(bottom_chrome_portal, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(root) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(bg));
                        tree.mark_dirty(root, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(inspector_strip_host) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(bg.with_alpha(238)));
                        tree.mark_dirty(inspector_strip_host, DIRTY_PAINT);
                    }
                    for (nid, fill) in [(composer_dock, bg), (dock_top_divider, border_col)] {
                        if let Some(node) = tree.get_node_mut(nid) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(fill));
                            tree.mark_dirty(nid, DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(mode_banner_host) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(bg));
                        tree.mark_dirty(mode_banner_host, DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let st_hdr_geom: AgentClientState = state.clone();
        let stick_for_spacer: Rc<Cell<bool>> = Rc::clone(&stick_to_bottom);
        let last_visible_inspector_h: Cell<f32> = Cell::new(0.0);
        let _: Effect = Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let vp_now: Size = vp_sig_chat.get();
            let kb_vis: bool = kb_vis_sig.get();
            let kb_h_now: f32 = kb_h_sig.get();
            let eff_kb_open: bool = kb_vis && kb_h_now > safe.get_bottom().max(0.0);
            let prefs: UserPreferences = prefs_sig.get();
            let mode_active_now: bool = chat_mode_sig.get().is_active();
            let inspector_open_now: bool = inspector_tab_sig.get().is_some();
            let _charter_shape: (bool, usize, usize, usize) = charter_sig
                .with(|c: &TaskCharter| {
                    (
                        c.has_active_content(),
                        c.get_milestones().len(),
                        c.get_hard_constraints().len(),
                        c.get_decisions_made().len(),
                    )
                })
                .unwrap_or((false, 0, 0, 0));
            let resync_tick_now: u64 = layout_resync_sig.get();
            let from_resync: bool = prev_prefs_resync.replace(resync_tick_now) != resync_tick_now;
            let has_vision_now: bool = cam_active_sig.get() || scr_active_sig.get();
            let has_attachments_now: bool = !pending_attachments_sig.get().is_empty();
            let has_approval_now: bool = dyn_blocks_sig
                .get()
                .iter()
                .any(|blk: &DynamicUiBlock| matches!(blk, DynamicUiBlock::ApprovalGate { .. }));
            let chrome_hidden_now: bool = chrome_hidden_sig.get()
                && st_hdr_geom.active_device_platform().is_mobile()
                && prefs.get_auto_hide_chrome_on_scroll();
            let next_max_w: Length = chat_reading_lane_max_width(prefs.get_reading_lane_width());
            let (lane_pad, msg_gap, _): (f32, f32, f32) =
                chat_density_metrics(prefs.get_density(), is_compact);
            let next_dock_pad: Edges = compute_dock_pad(
                is_compact,
                prefs.get_density(),
                eff_kb_open,
                safe.get_bottom().max(0.0),
            );
            let next_right_pad: f32 = if is_compact {
                lane_pad
            } else {
                lane_pad.max(DESKTOP_SCROLLBAR_GUTTER_PX)
            };
            let next_left_pad: f32 = if is_compact { lane_pad } else { next_right_pad };
            let next_inner_pad: Edges = Edges::new(0.0, next_right_pad, 0.0, next_left_pad);
            let vp_mode_now: WorkspaceViewportMode =
                AgentClientState::classify_viewport(vp_now.get_width());
            let (next_hdr_h, _, _, _): (f32, Edges, f32, f32) =
                compute_workspace_header_geometry_for_platform(
                    vp_now,
                    safe,
                    vp_mode_now,
                    false,
                    chat_host_platform,
                );
            let is_remote_now: bool = active_target_sig.get().is_remote();
            let base_top_pad: f32 = compute_chat_top_chrome_pad(vp_now, safe, chat_host_platform);
            let next_sym_pad: f32 = compute_chat_symmetric_chrome_pad(vp_now, safe, is_compact);
            let next_pop_max_h: f32 =
                AgentSafeSync::clamp_f32(vp_now.get_height() * 0.52, 180.0, 460.0);
            let next_inspector_pad: Edges = Edges::new(
                CHAT_INSPECTOR_STRIP_PAD_TOP_PX,
                lane_pad,
                CHAT_INSPECTOR_STRIP_PAD_BOTTOM_PX,
                lane_pad,
            );
            let next_pop_pad: Edges = Edges::new(0.0, lane_pad, 4.0, lane_pad);
            let should_resync_bottom: bool = handle_prefs.with_write(
                |tree: &mut SceneTree| {
                    let lane_safe_pad: Edges = Edges::new(safe.get_top().max(0.0), 0.0, 0.0, 0.0);
                    let scroll_safe_margin: Edges =
                        Edges::new(0.0, 0.0, safe.get_bottom().max(0.0), 0.0);
                    if let Some(node) = tree.get_node_mut(reading_lane_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_max_width() != next_max_w
                            || layout.get_padding() != lane_safe_pad
                        {
                            let _: &mut LayoutStyle =
                                layout.set_max_width(next_max_w).set_padding(lane_safe_pad);
                            tree.mark_dirty(reading_lane_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    let scroll_margin_changed: bool = tree
                        .get_node_mut(stream_scroll_node)
                        .is_some_and(|node: &mut SceneNode| -> bool {
                            let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                            let changed: bool = layout.get_margin() != scroll_safe_margin;
                            if changed {
                                let _: &mut LayoutStyle = layout.set_margin(scroll_safe_margin);
                            }
                            changed
                        });
                    if scroll_margin_changed {
                        tree.mark_dirty(stream_scroll_node, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    let banner_top: f32 = (next_hdr_h - safe.get_top().max(0.0)).max(0.0)
                        + 1.0
                        + CHAT_TOP_CHROME_GAP_PX;
                    let next_mode_banner_pad: Edges =
                        Edges::new(banner_top, lane_pad, 4.0, lane_pad);
                    if let Some(node) = tree.get_node_mut(mode_banner_host) {
                        let banner_disp: Display = if mode_active_now {
                            Display::Flex
                        } else {
                            Display::None
                        };
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_mode_banner_pad
                            || layout.get_display() != banner_disp
                        {
                            let _: &mut LayoutStyle = layout
                                .set_padding(next_mode_banner_pad)
                                .set_display(banner_disp);
                            tree.mark_dirty(mode_banner_host, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    let measured_banner_h: f32 = if mode_active_now {
                        tree.get_node(mode_banner_host)
                            .filter(|n: &&SceneNode| {
                                n.style_ref().get_layout().get_display() != Display::None
                            })
                            .map(|n: &SceneNode| {
                                n.get_layout_box().get_bounds().get_height().max(0.0)
                            })
                            .unwrap_or(0.0)
                    } else {
                        0.0
                    };
                    let inspector_top: f32 = if mode_active_now {
                        if measured_banner_h > banner_top + CHAT_LAYOUT_RESYNC_EPS_PX {
                            measured_banner_h
                        } else {
                            banner_top + CHAT_MODE_STICKY_SPACER_PX
                        }
                    } else {
                        banner_top
                    };
                    if let Some(node) = tree.get_node_mut(inspector_host) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.top_offset() != Some(inspector_top) {
                            let _: &mut LayoutStyle = layout.set_top(Some(inspector_top));
                            tree.mark_dirty(inspector_host, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    let measured_inspector_h: f32 = if inspector_open_now || is_remote_now {
                        let live_h: f32 = tree
                            .get_node(inspector_host)
                            .filter(|n: &&SceneNode| {
                                let st: &Style = n.style_ref();
                                st.get_layout().get_display() != Display::None
                                    && st.get_paint().get_pointer_events() != PointerEvents::None
                            })
                            .map(|n: &SceneNode| {
                                n.get_layout_box().get_bounds().get_height().max(0.0)
                            })
                            .unwrap_or(0.0);
                        if !chrome_hidden_now && live_h > CHAT_LAYOUT_RESYNC_EPS_PX {
                            last_visible_inspector_h.set(live_h);
                            live_h
                        } else if chrome_hidden_now {
                            last_visible_inspector_h.get()
                        } else {
                            live_h
                        }
                    } else {
                        last_visible_inspector_h.set(0.0);
                        0.0
                    };
                    let inspector_extra_pad: f32 =
                        if measured_inspector_h > CHAT_LAYOUT_RESYNC_EPS_PX {
                            measured_inspector_h + CHAT_TOP_CHROME_GAP_PX
                        } else if is_remote_now {
                            48.0
                        } else {
                            0.0
                        };
                    let next_top_pad: f32 = if mode_active_now {
                        4.0 + inspector_extra_pad
                    } else {
                        base_top_pad + inspector_extra_pad
                    };
                    if let Some(node) = tree.get_node_mut(inspector_strip_host) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_inspector_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_inspector_pad);
                            tree.mark_dirty(inspector_strip_host, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(inspector_popover_host) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pop_pad
                            || layout.get_max_height() != Length::Number(next_pop_max_h)
                        {
                            let _: &mut LayoutStyle = layout
                                .set_padding(next_pop_pad)
                                .set_max_height(Length::Number(next_pop_max_h));
                            tree.mark_dirty(inspector_popover_host, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    let raw_dock_h: f32 = tree
                        .get_node(composer_dock)
                        .filter(|n: &&SceneNode| {
                            n.style_ref().get_layout().get_display() != Display::None
                        })
                        .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_height())
                        .unwrap_or(0.0);
                    let measured_dock_h: f32 = if !chrome_hidden_now && raw_dock_h > 1.0 {
                        dock_h_for_prefs.set(raw_dock_h);
                        raw_dock_h
                    } else {
                        dock_h_for_prefs.get()
                    };
                    let next_bottom_spacer_h: f32 = compute_chat_bottom_spacer_height(
                        next_sym_pad,
                        has_vision_now,
                        has_attachments_now,
                        has_approval_now,
                        measured_dock_h,
                        vp_now.get_height(),
                    );
                    let mut bottom_spacer_grew: bool = false;
                    for (spacer_id, target_h) in [
                        (top_safe_spacer, next_top_pad),
                        (bottom_safe_spacer, next_bottom_spacer_h),
                    ] {
                        if let Some(node) = tree.get_node_mut(spacer_id) {
                            let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                            if layout.get_height() != Length::Number(target_h) {
                                if spacer_id == bottom_safe_spacer {
                                    let prev_h: f32 = match layout.get_height() {
                                        Length::Number(v) => v,
                                        _ => 0.0,
                                    };
                                    if target_h > prev_h + 1.0 {
                                        bottom_spacer_grew = true;
                                    }
                                }
                                let _: &mut LayoutStyle =
                                    layout.set_height(Length::Number(target_h));
                                tree.mark_dirty(spacer_id, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        }
                    }
                    if let Some(node) = tree.get_node_mut(stream_inner_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_inner_pad || layout.get_row_gap() != msg_gap
                        {
                            let _: &mut LayoutStyle = layout.set_padding(next_inner_pad);
                            let _: &mut LayoutStyle = layout.set_row_gap(msg_gap);
                            tree.mark_dirty(stream_inner_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(stream_body_node) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_row_gap() != msg_gap {
                            let _: &mut LayoutStyle = layout.set_row_gap(msg_gap);
                            tree.mark_dirty(stream_body_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(messages_host) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_row_gap() != msg_gap {
                            let _: &mut LayoutStyle = layout.set_row_gap(msg_gap);
                            tree.mark_dirty(messages_host, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(composer_dock_inner) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_dock_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_dock_pad);
                            tree.mark_dirty(composer_dock_inner, DIRTY_LAYOUT | DIRTY_PAINT);
                            tree.mark_dirty(composer_dock, DIRTY_LAYOUT | DIRTY_PAINT);
                            tree.mark_dirty(bottom_chrome_portal, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    let (_, _, _, prev_content_h): (f32, f32, f32, f32) = metrics_prefs.get();
                    metrics_prefs.set((
                        measured_banner_h,
                        measured_inspector_h,
                        measured_dock_h,
                        prev_content_h,
                    ));
                    let has_chat_content_now: bool =
                        !st_hdr_geom.get_chat_messages().get_untracked().is_empty()
                            || st_hdr_geom.get_composer_streaming().get_untracked();
                    let dyn_input_focused: bool =
                        kb_vis && is_dynamic_stream_input_focused(tree, stream_scroll_node);
                    if has_chat_content_now
                        && (kb_vis || bottom_spacer_grew)
                        && stick_for_spacer.get()
                        && !dyn_input_focused
                        && !has_unread_below_sig.get_untracked()
                    {
                        tree.request_scroll_into_view(stream_anchor);
                    }
                    bottom_spacer_grew
                },
                false,
            );
            let should_resync_chrome: bool = [
                mode_active_now,
                inspector_open_now,
                is_remote_now,
                should_resync_bottom,
            ]
            .into_iter()
            .any(|flag: bool| flag);
            if !from_resync && should_resync_chrome && !chrome_hidden_now {
                schedule_chat_layout_resync(
                    &ctx_resync_prefs,
                    &timer_resync_prefs,
                    &metrics_prefs,
                    resync_nodes,
                    (layout_resync_sig, has_unread_below_sig, jump_stream_sig),
                    CHAT_LAYOUT_RESYNC_MAX_TICKS,
                );
            }
        });
        let _: Effect = Effect::new(move || {
            let tele: TelemetryVisibility =
                prefs_sig.with_ref(|p: &UserPreferences| p.get_telemetry());
            let next_caption: String = raw_telemetry_sig
                .with_ref(|raw: &String| filter_composer_telemetry(raw.as_str(), tele));
            let _: bool = filtered_telemetry_sig.set_if_changed(next_caption);
        });
        let _: Effect = Effect::new(move || {
            let msg_count: usize = messages_sig.with_ref(Vec::len);
            let block_msg_count: usize = msg_blocks_sig.with_ref(BTreeMap::len);
            let dyn_block_count: usize = dyn_blocks_sig.with_ref(Vec::len);
            let is_streaming_now: bool = streaming_sig.get();
            let stream_len: usize = stream_content_sig.with_ref(String::len);
            let reasoning_len: usize = stream_reasoning_sig.with_ref(String::len);
            let live_calls_len: usize =
                stream_calls_sig.with_ref(|calls: &Vec<AgentCallRecord>| {
                    calls
                        .iter()
                        .map(|c: &AgentCallRecord| {
                            1 + c.get_output_text().len() + c.get_name().len()
                        })
                        .sum()
                });
            let live_timeline_weight: usize =
                stream_timeline_sig.with_ref(|segs: &Vec<ChatTimelineSegment>| {
                    segs.iter()
                        .map(|seg: &ChatTimelineSegment| match seg {
                            ChatTimelineSegment::Text { markdown } => 1 + markdown.len(),
                            ChatTimelineSegment::Reasoning { text } => 1 + text.len(),
                            ChatTimelineSegment::Call { call_id } => 1 + call_id.len(),
                            ChatTimelineSegment::DynamicBlock { .. } => 2,
                        })
                        .sum()
                });
            let live_dyn_len: usize = stream_dyn_blocks_sig.with_ref(Vec::len);
            let _vp_scroll: Size = vp_sig_chat.get();
            let _safe_scroll: SafeAreaInsets = safe_sig.get();
            let kb_scroll_open: bool = kb_vis_sig.get();
            let _mode_scroll: bool = chat_mode_sig.with_ref(ChatExecutionMode::is_active);
            let _inspector_scroll: bool = inspector_tab_sig.get().is_some();
            let _charter_scroll: bool = charter_sig.with_ref(TaskCharter::has_active_content);
            let _expanded_reasonings_len: usize = expanded_reasonings_sig.with_ref(BTreeSet::len);
            let scroll_resync_tick: u64 = layout_resync_sig.get();
            let from_scroll_resync: bool =
                prev_scroll_resync.replace(scroll_resync_tick) != scroll_resync_tick;
            let content_key: ChatScrollContentKey = (
                msg_count,
                block_msg_count,
                dyn_block_count,
                is_streaming_now,
                stream_len,
                reasoning_len,
                live_calls_len,
                live_dyn_len,
                live_timeline_weight,
                usize::from(kb_scroll_open),
            );
            let was_initialized: bool = scroll_content_initialized.replace(true);
            let content_changed: bool =
                !was_initialized || prev_scroll_content_key.replace(content_key) != content_key;
            let has_content: bool = msg_count > 0
                || block_msg_count > 0
                || dyn_block_count > 0
                || is_streaming_now
                || stream_len > 0
                || reasoning_len > 0
                || live_calls_len > 0
                || live_dyn_len > 0
                || live_timeline_weight > 0;
            if !has_content {
                let _: bool = has_unread_below_sig.set_if_changed(false);
                if content_changed {
                    handle_scroll.with_write(
                        |tree: &mut SceneTree| {
                            tree.set_scroll_offset(stream_scroll_node, Point::new(0.0, 0.0));
                        },
                        (),
                    );
                }
                return;
            }
            let mut next_unread: bool = false;
            handle_scroll.with_write(
                |tree: &mut SceneTree| {
                    let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let ((scroll_y, viewport_h, viewport_w, content_h), scroll_dirty): (
                        (f32, f32, f32, f32),
                        bool,
                    ) = tree
                        .get_node(stream_scroll_node)
                        .map(|n: &SceneNode| {
                            let lb: LayoutBox = n.get_layout_box();
                            (
                                (
                                    lb.get_scroll_offset().get_y(),
                                    lb.get_bounds().get_height(),
                                    lb.get_bounds().get_width(),
                                    lb.get_content_size().get_height(),
                                ),
                                n.get_dirty().intersects(dirty_sub),
                            )
                        })
                        .unwrap_or(((0.0, 0.0, 0.0, 0.0), false));
                    let inner_top_y: f32 = tree
                        .node_screen_bounds(stream_inner_node)
                        .map(|r: Rect| r.get_y())
                        .unwrap_or(0.0);
                    let active_turn_top_y: Option<f32> = if is_streaming_now {
                        tree.node_screen_bounds(streaming_host)
                            .map(|r: Rect| (r.get_y() - inner_top_y).max(0.0))
                            .or_else(|| {
                                tree.get_node(messages_host).map(|n: &SceneNode| {
                                    n.get_layout_box().get_bounds().get_height().max(0.0)
                                })
                            })
                    } else {
                        tree.children_iter(messages_host)
                            .next_back()
                            .and_then(|last_id: NodeId| tree.node_screen_bounds(last_id))
                            .map(|r: Rect| (r.get_y() - inner_top_y).max(0.0))
                    };
                    let streaming_unmounted: bool =
                        is_streaming_now && tree.children_iter(streaming_host).next().is_none();
                    let keep_stream_est: bool = !from_scroll_resync || scroll_dirty;
                    let est_stream_h: f32 = if is_streaming_now
                        && (keep_stream_est || streaming_unmounted)
                    {
                        stream_content_sig
                            .try_with_ref_untracked(|s: &String| {
                                estimate_streaming_content_height(s.as_str(), viewport_w.max(320.0))
                            })
                            .unwrap_or(0.0)
                    } else {
                        0.0
                    };
                    let bottom_spacer_h: f32 = tree
                        .get_node(bottom_safe_spacer)
                        .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_height().max(0.0))
                        .unwrap_or(0.0);
                    let trimmed_content_h: f32 = (content_h - bottom_spacer_h).max(0.0);
                    let effective_content_h: f32 = match active_turn_top_y {
                        Some(top_y) if est_stream_h > 0.0 => content_h.max(top_y + est_stream_h),
                        _ => content_h,
                    };
                    let effective_turn_content_h: f32 = match active_turn_top_y {
                        Some(top_y) if est_stream_h > 0.0 => {
                            trimmed_content_h.max(top_y + est_stream_h)
                        }
                        _ => trimmed_content_h,
                    };
                    let (pb, pi, pd, prev_ch): (f32, f32, f32, f32) = metrics_scroll.get();
                    let content_h_grew: bool = content_h > prev_ch + 0.5;
                    metrics_scroll.set((pb, pi, pd, content_h.max(0.0)));
                    let dyn_input_focused_scroll: bool =
                        kb_scroll_open && is_dynamic_stream_input_focused(tree, stream_scroll_node);
                    let scroll_unread_thresh: f32 =
                        resolve_chat_unread_threshold_px(has_unread_below_sig.get_untracked());
                    if hold_rel_for_auto_scroll.get() && stick_for_auto_scroll.get() {
                        let follow_trigger: bool = content_changed || content_h_grew;
                        if (follow_trigger || from_scroll_resync) && !dyn_input_focused_scroll {
                            tree.request_scroll_into_view(stream_anchor);
                        }
                        next_unread = false;
                        return;
                    }
                    let measured_latest_vp: Option<(Option<f32>, f32)> =
                        measure_chat_latest_vs_viewport_bottom(
                            tree,
                            (
                                stream_scroll_node,
                                messages_host,
                                streaming_host,
                                composer_dock,
                            ),
                            (dock_h_for_scroll.get(), is_streaming_now, est_stream_h),
                        );
                    let measured_content_h: f32 = if is_streaming_now {
                        effective_content_h
                    } else {
                        content_h
                    };
                    let measured_max_scroll_y: f32 = (measured_content_h - viewport_h).max(0.0);
                    let at_physical_bottom: bool = !chat_scroll_can_advance_down_with_threshold(
                        scroll_y,
                        measured_max_scroll_y,
                        scroll_unread_thresh,
                    );
                    let action: SmartScrollAction = resolve_smart_chat_auto_scroll(
                        stick_for_auto_scroll.get(),
                        scroll_y,
                        viewport_h,
                        effective_turn_content_h,
                        active_turn_top_y,
                    );
                    match action {
                        SmartScrollAction::FollowBottom => {
                            if (content_changed
                                || content_h_grew
                                || (is_streaming_now && from_scroll_resync))
                                && !dyn_input_focused_scroll
                                && !streaming_unmounted
                            {
                                tree.request_scroll_into_view(stream_anchor);
                            }
                            next_unread = false;
                        }
                        SmartScrollAction::HoldTurnStart => {
                            let turn_top: f32 = active_turn_top_y.unwrap_or(0.0).max(0.0);
                            let desired_y: f32 = if turn_top <= viewport_h * 0.35 {
                                0.0
                            } else {
                                (turn_top - 16.0).max(0.0)
                            };
                            let clamped_desired_y: f32 = if content_changed {
                                desired_y.min(measured_max_scroll_y)
                            } else {
                                scroll_y
                            };
                            let applied_delta_y: f32 = if content_changed
                                && !dyn_input_focused_scroll
                                && (scroll_y - clamped_desired_y).abs() > 2.0
                            {
                                tree.set_scroll_offset(
                                    stream_scroll_node,
                                    Point::new(0.0, clamped_desired_y),
                                );
                                clamped_desired_y - scroll_y
                            } else {
                                0.0
                            };
                            let can_scroll_after_hold: bool =
                                chat_scroll_can_advance_down_with_threshold(
                                    clamped_desired_y,
                                    measured_max_scroll_y,
                                    scroll_unread_thresh,
                                );
                            next_unread = if !can_scroll_after_hold {
                                false
                            } else {
                                match measured_latest_vp {
                                    Some((Some(latest_y), vis_bottom)) => {
                                        is_latest_chat_message_below_viewport(
                                            Some(latest_y - applied_delta_y),
                                            vis_bottom,
                                            scroll_unread_thresh,
                                        )
                                    }
                                    _ => compute_chat_has_unread_below(
                                        action,
                                        clamped_desired_y,
                                        viewport_h,
                                        measured_content_h,
                                        has_content,
                                    ),
                                }
                            };
                        }
                        SmartScrollAction::UserScrolledAway => {
                            next_unread = if at_physical_bottom {
                                false
                            } else {
                                match measured_latest_vp {
                                    Some((Some(latest_y), vis_bottom)) => {
                                        is_latest_chat_message_below_viewport(
                                            Some(latest_y),
                                            vis_bottom,
                                            scroll_unread_thresh,
                                        )
                                    }
                                    Some((None, _)) => false,
                                    None => compute_chat_has_unread_below(
                                        action,
                                        scroll_y,
                                        viewport_h,
                                        measured_content_h,
                                        has_content,
                                    ),
                                }
                            };
                        }
                    }
                },
                (),
            );
            let _: bool = has_unread_below_sig.set_if_changed(has_content && next_unread);
            if !from_scroll_resync && has_content && (content_changed || next_unread) {
                schedule_chat_layout_resync(
                    &ctx_resync_scroll,
                    &timer_resync_scroll,
                    &metrics_scroll,
                    resync_nodes,
                    (layout_resync_sig, has_unread_below_sig, jump_stream_sig),
                    CHAT_LAYOUT_RESYNC_MAX_TICKS,
                );
            }
        });
        Effect::new(move || {
            let idx: usize = model_idx_sig.get();
            let store: ModelConfigStore = st_model_watch.get_model_store().get_untracked();
            let current_thread_pid: String = st_model_watch
                .get_active_thread_model_profile_id()
                .get_untracked();
            let effective_pid: &str = if !current_thread_pid.is_empty() {
                current_thread_pid.as_str()
            } else {
                store.get_active_profile_id().as_str()
            };
            if let Some(chosen) = store.get_profiles().get(idx)
                && chosen.get_id().as_str() != effective_pid
            {
                let _: bool = st_model_watch.select_thread_model_profile(chosen.get_id());
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, panel_scope);
        },
        (),
    );
    root
}

/// Animates the top-anchored detached Chat inspector popover symmetrically using unified `MOTION_POPOVER_SECS` (`300ms`) enter/exit transitions without double-fading or sliding `inspector_host`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Outer floating inspector portal container (`inspector_host`).
/// - `NodeId` - Inner detached inspector popover surface (`inspector_popover_host`).
/// - `bool` - `true` when opening the popover, `false` when closing.
/// - `bool` - Whether the remote execution strip remains visible inside `inspector_host`.
/// - `bool` - When `true`, settles instantaneously (`0ms`) without scheduling animation frames.
fn animate_top_inspector_popover(
    tree: &mut SceneTree,
    inspector_host: NodeId,
    inspector_popover_host: NodeId,
    open: bool,
    has_remote_bar: bool,
    reduced_motion: bool,
) {
    let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
    let dirty_all: u16 = dirty_layout | DIRTY_PAINT;
    if open {
        let was_visible: bool = tree
            .get_node(inspector_host)
            .is_some_and(|n: &SceneNode| n.style_ref().get_layout().get_display() != Display::None)
            && tree
                .get_node(inspector_popover_host)
                .is_some_and(|n: &SceneNode| {
                    n.style_ref().get_layout().get_display() != Display::None
                });
        let (start_op, start_tx, start_ty, start_sc): (f32, f32, f32, f32) = if was_visible {
            tree.get_node(inspector_popover_host)
                .map(|n: &SceneNode| {
                    let p: PaintStyle = n.style_ref().get_paint();
                    let tf: Transform2D = p.get_transform();
                    (
                        p.get_opacity().clamp(0.0, 1.0),
                        tf.get_translate_x(),
                        tf.get_translate_y(),
                        tf.get_scale_x().clamp(0.5, 1.0),
                    )
                })
                .unwrap_or((
                    0.0,
                    0.0,
                    MOTION_POPOVER_OFFSET_Y_PX,
                    MOTION_POPOVER_FROM_SCALE,
                ))
        } else {
            (
                0.0,
                0.0,
                MOTION_POPOVER_OFFSET_Y_PX,
                MOTION_POPOVER_FROM_SCALE,
            )
        };
        tree.cancel_node_transitions(inspector_host);
        tree.cancel_node_transitions(inspector_popover_host);
        if let Some(node) = tree.get_node_mut(inspector_host) {
            let st_mut: &mut Style = node.get_mut_style();
            let _: &mut LayoutStyle = st_mut.get_mut_layout().set_display(Display::Flex);
            let _: &mut PaintStyle = st_mut
                .get_mut_paint()
                .set_pointer_events(PointerEvents::Auto)
                .set_opacity(1.0)
                .set_transform(Transform2D::default());
            tree.mark_dirty(inspector_host, dirty_all);
        }
        if let Some(node) = tree.get_node_mut(inspector_popover_host) {
            let st_mut: &mut Style = node.get_mut_style();
            let _: &mut LayoutStyle = st_mut.get_mut_layout().set_display(Display::Flex);
            let _: &mut PaintStyle = st_mut
                .get_mut_paint()
                .set_pointer_events(PointerEvents::Auto);
        }
        if reduced_motion {
            snap_node_motion_rest(tree, inspector_popover_host);
            tree.mark_dirty(inspector_popover_host, dirty_all);
            return;
        }
        if let Some(node) = tree.get_node_mut(inspector_popover_host) {
            let _: &mut PaintStyle = node
                .get_mut_style()
                .get_mut_paint()
                .set_opacity(start_op)
                .set_transform(Transform2D::new(
                    start_tx, start_ty, start_sc, start_sc, 0.0,
                ));
            tree.mark_dirty(inspector_popover_host, dirty_all);
        }
        let pop_in: NodeTransition = {
            let mut item_val: NodeTransition =
                NodeTransition::for_node(inspector_popover_host).with_duration(MOTION_POPOVER_SECS);
            let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_ENTER);
            item_val
        }
        .with_opacity(start_op, 1.0)
        .with_offset(Point::new(start_tx, start_ty), Point::new(0.0, 0.0))
        .with_scale(start_sc, 1.0);
        tree.start_transition(pop_in);
    } else {
        let was_open: bool = tree
            .get_node(inspector_popover_host)
            .is_some_and(|n: &SceneNode| n.style_ref().get_layout().get_display() != Display::None);
        tree.clear_subtree_hover(inspector_popover_host);
        tree.cancel_node_transitions(inspector_popover_host);
        tree.cancel_node_transitions(inspector_host);
        if reduced_motion || !was_open {
            if let Some(node) = tree.get_node_mut(inspector_popover_host) {
                let st_mut: &mut Style = node.get_mut_style();
                let _: &mut LayoutStyle = st_mut.get_mut_layout().set_display(Display::None);
                let _: &mut PaintStyle = st_mut
                    .get_mut_paint()
                    .set_pointer_events(PointerEvents::None)
                    .set_opacity(1.0)
                    .set_transform(Transform2D::default());
                tree.mark_dirty(inspector_popover_host, dirty_all);
            }
            if !has_remote_bar && let Some(node) = tree.get_node_mut(inspector_host) {
                let st_mut: &mut Style = node.get_mut_style();
                let _: &mut LayoutStyle = st_mut.get_mut_layout().set_display(Display::None);
                let _: &mut PaintStyle = st_mut
                    .get_mut_paint()
                    .set_pointer_events(PointerEvents::None)
                    .set_opacity(1.0)
                    .set_transform(Transform2D::default());
                tree.mark_dirty(inspector_host, dirty_all);
            }
            return;
        }
        let (cur_op, cur_tx, cur_ty, cur_sc): (f32, f32, f32, f32) = tree
            .get_node(inspector_popover_host)
            .map(|n: &SceneNode| {
                let p: PaintStyle = n.style_ref().get_paint();
                let tf: Transform2D = p.get_transform();
                (
                    p.get_opacity().clamp(0.0, 1.0),
                    tf.get_translate_x(),
                    tf.get_translate_y(),
                    tf.get_scale_x().clamp(0.5, 1.0),
                )
            })
            .unwrap_or((1.0, 0.0, 0.0, 1.0));
        if let Some(node) = tree.get_node_mut(inspector_popover_host) {
            let _: &mut PaintStyle = node
                .get_mut_style()
                .get_mut_paint()
                .set_pointer_events(PointerEvents::None);
            tree.mark_dirty(inspector_popover_host, DIRTY_PAINT);
        }
        let pop_out: NodeTransition = {
            let mut item_val: NodeTransition =
                NodeTransition::for_node(inspector_popover_host).with_duration(MOTION_POPOVER_SECS);
            let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
            item_val = item_val.with_opacity(cur_op, 0.0);
            item_val = item_val.with_offset(
                Point::new(cur_tx, cur_ty),
                Point::new(0.0, MOTION_POPOVER_OFFSET_Y_PX),
            );
            item_val = item_val.with_scale(cur_sc, MOTION_POPOVER_FROM_SCALE);
            let _: &mut NodeTransition = item_val.set_hide_on_complete(true);
            item_val
        };
        tree.start_transition(pop_out);
        if !has_remote_bar {
            if let Some(node) = tree.get_node_mut(inspector_host) {
                let _: &mut PaintStyle = node
                    .get_mut_style()
                    .get_mut_paint()
                    .set_pointer_events(PointerEvents::None)
                    .set_opacity(1.0)
                    .set_transform(Transform2D::default());
                tree.mark_dirty(inspector_host, DIRTY_PAINT);
            }
            let host_hold: NodeTransition = {
                let mut item_val: NodeTransition =
                    NodeTransition::fade(inspector_host, 1.0, 1.0, MOTION_POPOVER_SECS, true);
                let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
                item_val
            };
            tree.start_transition(host_hold);
        }
    }
}

/// Renders the fullscreen 2D-scrollable live Agent Call Topology viewer overlay backing [`TopologyFullscreenModal`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted fullscreen topology overlay handle.
#[must_use]
pub(crate) fn render_topology_fullscreen_modal(
    state: &AgentClientState,
    tokens: ThemeTokens,
) -> NodeId {
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let lp: ThemePalette = init_tok.get_palette();
    let lg: ThemeGeometry = init_tok.get_geometry();
    let is_open_sig: Signal<bool> = state.get_topology_fullscreen_open();
    let locale_sig: Signal<AppLocale> = state.get_active_locale();
    let selected_topo_sig: Signal<Option<String>> = state.get_selected_topology_node_id();
    let st_memo: AgentClientState = state.clone();
    let graph_memo: Memo<AgentCallTopologyGraph> = Memo::new(move || {
        if !is_open_sig.get() {
            return AgentCallTopologyGraph::default();
        }
        build_session_call_topology_for_state(&st_memo)
    });
    let initial_graph: AgentCallTopologyGraph = ReactiveRuntime::untracked(|| graph_memo.get());
    let title_host_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
    };
    let build_title = move || -> Vec<NodeId> {
        if !is_open_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let loc: AppLocale = locale_sig.get();
        let title_str: &str = t(loc, I18N_KEY_CHAT_TOPOLOGY_CANVAS_A11Y);
        let title_style: Style = style! {
            Text::Size(Length::Number(16.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live_tok.get_palette().get_foreground())
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        vec![view! {
            text {
                style: title_style
                { title_str }
            }
        }]
    };
    let build_summary_badge = move || -> Vec<NodeId> {
        if !is_open_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let loc: AppLocale = locale_sig.get();
        let graph: AgentCallTopologyGraph = graph_memo.get();
        let summary_text: String = t(loc, I18N_KEY_TOPOLOGY_FULLSCREEN_SUMMARY)
            .replace(CHAT_TPL_NODES, &graph.get_nodes().len().to_string())
            .replace(CHAT_TPL_EDGES, &graph.get_edges().len().to_string());
        vec![view! {
            EuvBadge {
                label: summary_text
                tone: if graph.get_live_active() {
                    EuvTone::Primary
                } else {
                    EuvTone::Neutral
                }
                tokens: live_tok
            }
        }]
    };
    let badge_host_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let summary_badge_host: NodeId = view! {
        row {
            style: badge_host_style
            bind_children: build_summary_badge
        }
    };
    let st_close: AgentClientState = state.clone();
    let build_close_btn = move || -> Vec<NodeId> {
        if !is_open_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let loc: AppLocale = locale_sig.get();
        let close_lbl: String = t(loc, I18N_KEY_TOPOLOGY_FULLSCREEN_CLOSE).to_string();
        let st_close_click: AgentClientState = st_close.clone();
        vec![view! {
            EuvButton {
                label: close_lbl
                tokens: live_tok
                outline()
                small()
                on_click: move |_: &Event| {
                    st_close_click.close_topology_fullscreen();
                }
            }
        }]
    };
    let close_host_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let hdr_right_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Flex::Shrink(FlexFactor::None)
    };
    let hdr_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(lp.get_card())
        Flex::Shrink(FlexFactor::None)
    };
    let div_node: NodeId = view! {
        EuvDivider {
            tokens: init_tok
        }
    };
    let scroll_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Height::Min(Length::Number(0.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Layout::Overflow(Overflow::Scroll)
        Interact::StopScroll(Toggle::On)
        Paint::Background(lp.get_background())
        Space::Padding(Edges::all(SPACE_MD))
    };
    let vp_now: Size = Context::current().get_viewport_size().get_untracked();
    let fs_min_w: f32 = (vp_now.get_width() - SPACE_MD * 2.0).max(720.0);
    let fs_min_h: f32 = (vp_now.get_height() - 180.0).max(400.0);
    let (scroll_node, _): (NodeId, NodeId) = mount_live_topology_viewport(
        initial_graph,
        state,
        graph_memo,
        Size::new(fs_min_w, fs_min_h),
        Some(scroll_style),
        (true, Some(is_open_sig)),
        tokens,
    );
    let st_footer: AgentClientState = state.clone();
    let build_fs_footer = move || -> Vec<NodeId> {
        if !is_open_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let cur_pal: ThemePalette = live_tok.get_palette();
        let loc: AppLocale = locale_sig.get();
        let selected_id_opt: Option<String> = selected_topo_sig.get();
        let graph: AgentCallTopologyGraph = graph_memo.get();
        let chips_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(6.0))
            Flex::Shrink(FlexFactor::None)
        };
        let chips_row: NodeId = view! {
            row {
                style: chips_style
            }
        };
        let mut chip_nodes: Vec<NodeId> = Vec::with_capacity(graph.get_nodes().len());
        for node in graph.get_nodes().iter() {
            let is_sel: bool = selected_id_opt.as_deref() == Some(node.get_id().as_str());
            let lbl: String = if node.get_call_count() > 0 {
                format!("{} ({})", node.get_label(), node.get_call_count())
            } else {
                node.get_label().clone()
            };
            let nid_click: String = node.get_id().clone();
            let st_chip: AgentClientState = st_footer.clone();
            let chip: NodeId =
                mount_inspector_mini_chip(None, &lbl, &lbl, is_sel, live_tok, move |_: &Event| {
                    let cur: Option<String> =
                        st_chip.get_selected_topology_node_id().get_untracked();
                    if cur.as_deref() == Some(nid_click.as_str()) {
                        st_chip.select_topology_node(None);
                    } else {
                        st_chip.select_topology_node(Some(nid_click.clone()));
                    }
                });
            chip_nodes.push(chip);
        }
        let ctx_f: Context = Context::current();
        ctx_f.get_scene().with_write(
            |tree: &mut SceneTree| {
                for chip in chip_nodes.into_iter() {
                    tree.append_child(chips_row, chip);
                }
            },
            (),
        );
        let detail_text: String = if let Some(sel_id) = selected_id_opt.as_deref()
            && let Some(node) = graph
                .get_nodes()
                .iter()
                .find(|n: &&AgentTopologyNode| n.get_id().as_str() == sel_id)
        {
            let dur_str: String = format_compact_duration_ms(node.get_total_duration_ms());
            let calls_meta: String = t(loc, I18N_KEY_CHAT_TOPOLOGY_DETAIL_CALLS)
                .replace(CHAT_TPL_COUNT, &node.get_call_count().to_string())
                .replace(CHAT_TPL_DURATION, &dur_str);
            format!(
                "{} · {} · {calls_meta}",
                node.get_label(),
                node.get_role_badge()
            )
        } else {
            t(loc, I18N_KEY_CHAT_TOPOLOGY_DETAIL_HINT).to_string()
        };
        let detail_lbl_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(cur_pal.get_muted_foreground())
            Text::Overflow(TextOverflow::Wrap)
            Flex::Shrink(FlexFactor::None)
        };
        let detail_node: NodeId = view! {
            text {
                style: detail_lbl_style
                { detail_text }
            }
        };
        vec![chips_row, detail_node]
    };
    let footer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD))
        Paint::Background(lp.get_card())
        Paint::Border(Border::new(lg.get_border_width(), lp.get_border()))
        Flex::Shrink(FlexFactor::None)
    };
    let root_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Paint::Background(lp.get_background())
        Layout::Overflow(Overflow::Hidden)
    };
    let body: NodeId = view! {
        column {
            style: root_style
            row {
                style: hdr_style
                row {
                    style: title_host_style
                    bind_children: build_title
                }
                row {
                    style: hdr_right_style
                    { summary_badge_host }
                    row {
                        style: close_host_style
                        bind_children: build_close_btn
                    }
                }
            }
            { div_node }
            { scroll_node }
            column {
                style: footer_style
                bind_children: build_fs_footer
            }
        }
    };
    let topo_fs_loc: AppLocale = state.active_locale_untracked();
    mount_fullscreen_overlay(
        state,
        OverlayLayer::TopologyFullscreenModal,
        t(topo_fs_loc, I18N_KEY_CHAT_A11Y_TOPOLOGY_FULLSCREEN_DIALOG),
        CHAT_TOPOLOGY_FULLSCREEN_OVERLAY_NAME,
        body,
        true,
        tokens,
    )
}
