use super::*;

/// Returns whether the user has enabled reduced-motion accessibility mode on `state`.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `bool` - `true` when all non-essential UI animations must settle instantaneously (`0ms`).
#[must_use]
pub(crate) fn is_app_reduced_motion(state: &AgentClientState) -> bool {
    state.get_reduced_motion().get_untracked() || ThemeTokens::is_reduced_motion()
}

/// Resets opacity and 2D transform to settled identity values and cancels any active transitions on `node`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Target scene node to snap cleanly to rest state.
pub(crate) fn snap_node_motion_rest(tree: &mut SceneTree, node: NodeId) {
    tree.cancel_node_transitions(node);
    if let Some(scene_node) = tree.get_node_mut(node) {
        let _: &mut PaintStyle = scene_node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(1.0)
            .set_transform(Transform2D::default());
        tree.mark_dirty(node, DIRTY_PAINT);
    }
}

/// Applies a crisp `220ms EaseOutQuint` micro-interaction feedback pulse to an interactive button, card, or tab.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Interactive target node handle.
/// - `bool` - When `true`, snaps immediately without scheduling any animation frames.
pub(crate) fn attach_micro_transition(tree: &mut SceneTree, node: NodeId, reduced_motion: bool) {
    if reduced_motion {
        snap_node_motion_rest(tree, node);
        return;
    }
    tree.cancel_node_transitions(node);
    let transition: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(node);
        let _: &mut NodeTransition = item_val
            .set_duration(APP_MOTION_MICRO_SECS)
            .set_easing(MOTION_EASE_DEFAULT)
            .set_from_opacity(MOTION_MICRO_FROM_OPACITY)
            .set_to_opacity(1.0);
        item_val
    };
    tree.start_transition(transition);
}

/// Plays a unified `220ms EaseOutQuint` fade and `14px` upward glide transition when switching center stage views.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Incoming center view container node.
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub(crate) fn animate_center_view_enter(
    tree: &mut SceneTree,
    container: NodeId,
    reduced_motion: bool,
) {
    if reduced_motion {
        snap_node_motion_rest(tree, container);
        return;
    }
    tree.cancel_node_transitions(container);
    if let Some(node) = tree.get_node_mut(container) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(MOTION_OVERLAY_FROM_OPACITY)
            .set_transform(Transform2D::new(0.0, MOTION_VIEW_ENTER_Y_PX, 1.0, 1.0, 0.0));
        tree.mark_dirty(container, DIRTY_PAINT);
    }
    let transition: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(container);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_VIEW_SECS)
            .set_easing(MOTION_EASE_DEFAULT)
            .set_from_opacity(MOTION_OVERLAY_FROM_OPACITY)
            .set_to_opacity(1.0)
            .set_from_ty(MOTION_VIEW_ENTER_Y_PX)
            .set_to_ty(0.0);
        item_val
    };
    tree.start_transition(transition);
}

/// Plays a horizontal edge-to-edge slide entrance aligned 1-to-1 with `euv` showcase mobile route transitions.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Incoming mobile view container node.
/// - `f32` - Slide direction (`+1.0` entering from right edge, `-1.0` entering from left edge).
/// - `f32` - Viewport logical width in pixels (clamped to `>= 320.0`).
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub(crate) fn animate_mobile_page_slide_enter(
    tree: &mut SceneTree,
    container: NodeId,
    direction: f32,
    viewport_width: f32,
    reduced_motion: bool,
) {
    if reduced_motion {
        snap_node_motion_rest(tree, container);
        return;
    }
    let dir: f32 = if direction < 0.0 { -1.0 } else { 1.0 };
    let slide_w: f32 = viewport_width.max(320.0);
    let start_x: f32 = dir * slide_w;
    let dur: f32 = ThemeTokens::motion_duration(MOTION_EMPHASIZED_SECS);
    tree.cancel_node_transitions(container);
    if dur <= 0.0 {
        snap_node_motion_rest(tree, container);
        return;
    }
    if let Some(node) = tree.get_node_mut(container) {
        let style_mut: &mut Style = node.get_mut_style();
        let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
        let _: &mut PaintStyle = style_mut
            .get_mut_paint()
            .set_pointer_events(PointerEvents::Auto)
            .set_opacity(1.0)
            .set_transform(Transform2D::new(start_x, 0.0, 1.0, 1.0, 0.0));
        tree.mark_dirty(container, DIRTY_LAYOUT | DIRTY_PAINT);
    }
    let transition: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::slide_fade(
            container,
            Point::new(start_x, 0.0),
            Point::new(0.0, 0.0),
            1.0,
            1.0,
            dur,
            false,
        );
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
        item_val
    };
    tree.start_transition(transition);
}

/// Plays a unified lightweight upward fade-glide entrance when switching inner tab or panel views.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Tab body host node handle.
/// - `bool` - When `true`, snaps immediately (`0ms`) without scheduling animation frames.
pub(crate) fn animate_tab_content_enter(
    tree: &mut SceneTree,
    container: NodeId,
    reduced_motion: bool,
) {
    if reduced_motion {
        snap_node_motion_rest(tree, container);
        return;
    }
    tree.cancel_node_transitions(container);
    if let Some(node) = tree.get_node_mut(container) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(MOTION_OVERLAY_FROM_OPACITY)
            .set_transform(Transform2D::new(0.0, MOTION_REVEAL_Y_PX, 1.0, 1.0, 0.0));
        tree.mark_dirty(container, DIRTY_PAINT);
    }
    let transition: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(container);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_VIEW_SECS)
            .set_easing(MOTION_EASE_DEFAULT)
            .set_from_opacity(MOTION_OVERLAY_FROM_OPACITY)
            .set_to_opacity(1.0)
            .set_from_ty(MOTION_REVEAL_Y_PX)
            .set_to_ty(0.0);
        item_val
    };
    tree.start_transition(transition);
}

/// Reads the current paint opacity of `node` clamped to `[0.0, 1.0]`, returning `fallback` when missing.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree reference.
/// - `NodeId` - Target scene node handle.
/// - `f32` - Fallback opacity returned when `node` does not exist.
///
/// # Returns
///
/// - `f32` - Clamped opacity value in `[0.0, 1.0]`.
#[must_use]
fn read_node_opacity(tree: &SceneTree, node: NodeId, fallback: f32) -> f32 {
    tree.get_node(node)
        .map(|scene_node: &SceneNode| {
            scene_node
                .style_ref()
                .get_paint()
                .get_opacity()
                .clamp(0.0, 1.0)
        })
        .unwrap_or(fallback)
}

/// Reads whether `node` currently has `Display != Display::None`.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree reference.
/// - `NodeId` - Target scene node handle.
///
/// # Returns
///
/// - `bool` - `true` when `node` exists and is displayed.
#[must_use]
pub(crate) fn is_node_displayed(tree: &SceneTree, node: NodeId) -> bool {
    tree.get_node(node).is_some_and(|scene_node: &SceneNode| {
        scene_node.style_ref().get_layout().get_display() != Display::None
    })
}

/// Reads the current horizontal and vertical paint translation plus uniform scale of `node`.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree reference.
/// - `NodeId` - Target scene node handle.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Tuple `(translate_x, translate_y, scale_x)`.
#[must_use]
fn read_node_transform_metrics(tree: &SceneTree, node: NodeId) -> (f32, f32, f32) {
    tree.get_node(node)
        .map(|scene_node: &SceneNode| {
            let tf: Transform2D = scene_node.style_ref().get_paint().get_transform();
            (tf.get_translate_x(), tf.get_translate_y(), tf.get_scale_x())
        })
        .unwrap_or((0.0, 0.0, 1.0))
}

/// Immediately hides `backdrop` with `Display::None`, disables pointer events, and resets both `backdrop` and `surface` to identity paint state.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop node handle.
/// - `NodeId` - Inner modal, drawer, or full-screen surface node handle.
fn hide_overlay_immediately(tree: &mut SceneTree, backdrop: NodeId, surface: NodeId) {
    tree.clear_subtree_hover(backdrop);
    tree.cancel_subtree_transitions(backdrop);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let style_mut: &mut Style = node.get_mut_style();
        let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::None);
        let _: &mut PaintStyle = style_mut
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None)
            .set_opacity(1.0)
            .set_transform(Transform2D::default());
    }
    if let Some(node) = tree.get_node_mut(surface) {
        let _: &mut LayoutStyle = node
            .get_mut_style()
            .get_mut_layout()
            .set_display(Display::Flex);
    }
    snap_node_motion_rest(tree, surface);
    let dirty_all: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
    tree.mark_dirty(backdrop, dirty_all);
}

/// Plays a unified `300ms EaseOutQuint` backdrop scrim fade (`0.0 -> 1.0`) and `0.94 -> 1.0` dialog scale + `18px` upward settle when opening a modal or Command Palette.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Modal dialog surface card node.
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub(crate) fn animate_modal_enter(
    tree: &mut SceneTree,
    backdrop: NodeId,
    dialog: NodeId,
    reduced_motion: bool,
) {
    let was_visible: bool = is_node_displayed(tree, backdrop) && is_node_displayed(tree, dialog);
    let start_bg_op: f32 = if was_visible {
        read_node_opacity(tree, backdrop, MOTION_OVERLAY_FROM_OPACITY)
    } else {
        MOTION_OVERLAY_FROM_OPACITY
    }
    .max(0.02);
    let (dlg_tx, dlg_ty, dlg_sc): (f32, f32, f32) = if was_visible {
        read_node_transform_metrics(tree, dialog)
    } else {
        (0.0, MOTION_MODAL_ENTER_Y_PX, MOTION_MODAL_FROM_SCALE)
    };
    let start_dlg_op: f32 = if was_visible {
        read_node_opacity(tree, dialog, MOTION_OVERLAY_FROM_OPACITY)
    } else {
        MOTION_OVERLAY_FROM_OPACITY
    }
    .max(0.02);
    tree.cancel_node_transitions(backdrop);
    tree.cancel_node_transitions(dialog);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let style_mut: &mut Style = node.get_mut_style();
        let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
        let _: &mut PaintStyle = style_mut
            .get_mut_paint()
            .set_pointer_events(PointerEvents::Auto)
            .set_opacity(if reduced_motion { 1.0 } else { start_bg_op })
            .set_transform(Transform2D::default());
    }
    if let Some(node) = tree.get_node_mut(dialog) {
        let _: &mut LayoutStyle = node
            .get_mut_style()
            .get_mut_layout()
            .set_display(Display::Flex);
    }
    let dirty_all: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
    tree.mark_dirty(backdrop, dirty_all);
    if reduced_motion {
        snap_node_motion_rest(tree, dialog);
        tree.mark_dirty(dialog, dirty_all);
        return;
    }
    if let Some(node) = tree.get_node_mut(dialog) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(start_dlg_op)
            .set_transform(Transform2D::new(dlg_tx, dlg_ty, dlg_sc, dlg_sc, 0.0));
        tree.mark_dirty(dialog, dirty_all);
    }
    let bg_fade: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, start_bg_op, 1.0, MOTION_MODAL_SECS, false);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_DEFAULT);
        item_val
    };
    tree.start_transition(bg_fade);
    let dialog_enter: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(dialog);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_MODAL_SECS)
            .set_easing(MOTION_EASE_DEFAULT)
            .set_from_opacity(start_dlg_op)
            .set_to_opacity(1.0)
            .set_from_tx(dlg_tx)
            .set_to_tx(0.0)
            .set_from_ty(dlg_ty)
            .set_to_ty(0.0)
            .set_from_scale(dlg_sc)
            .set_to_scale(1.0);
        item_val
    };
    tree.start_transition(dialog_enter);
}

/// Plays a symmetric `300ms EaseOutCubic` modal dismiss transition, hiding both backdrop and dialog only upon completion and immediately releasing pointer capture.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Modal dialog surface card node.
/// - `bool` - When `true`, hides immediately (`0ms`) with zero active animations.
pub(crate) fn animate_modal_exit(
    tree: &mut SceneTree,
    backdrop: NodeId,
    dialog: NodeId,
    reduced_motion: bool,
) {
    if reduced_motion || !is_node_displayed(tree, backdrop) {
        hide_overlay_immediately(tree, backdrop, dialog);
        return;
    }
    let cur_bg_op: f32 = read_node_opacity(tree, backdrop, 1.0);
    let cur_dlg_op: f32 = read_node_opacity(tree, dialog, 1.0);
    let (cur_tx, cur_ty, cur_sc): (f32, f32, f32) = read_node_transform_metrics(tree, dialog);
    tree.clear_subtree_hover(backdrop);
    tree.cancel_subtree_transitions(backdrop);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        tree.mark_dirty(backdrop, DIRTY_PAINT);
    }
    let bg_out: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, cur_bg_op, 0.0, MOTION_MODAL_EXIT_SECS, true);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
        item_val
    };
    tree.start_transition(bg_out);
    let dialog_out: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(dialog);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_MODAL_EXIT_SECS)
            .set_easing(MOTION_EASE_EXIT)
            .set_from_opacity(cur_dlg_op)
            .set_to_opacity(0.0)
            .set_from_tx(cur_tx)
            .set_to_tx(0.0)
            .set_from_ty(cur_ty)
            .set_to_ty(MOTION_MODAL_ENTER_Y_PX)
            .set_from_scale(cur_sc)
            .set_to_scale(MOTION_MODAL_FROM_SCALE)
            .set_hide_on_complete(true);
        item_val
    };
    tree.start_transition(dialog_out);
}

/// Plays a unified `300ms EaseOutQuint` backdrop fade and true directional horizontal slide-in (`-width -> 0` or `+width -> 0`) for side drawers.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Sliding drawer panel node.
/// - `f32` - Full off-screen horizontal offset in logical pixels (`-panel_width` for left drawer, `+panel_width` for right drawer).
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub(crate) fn animate_drawer_enter(
    tree: &mut SceneTree,
    backdrop: NodeId,
    panel: NodeId,
    from_offset_x: f32,
    reduced_motion: bool,
) {
    let was_visible: bool = is_node_displayed(tree, backdrop);
    let start_bg_op: f32 = if was_visible {
        read_node_opacity(tree, backdrop, MOTION_OVERLAY_FROM_OPACITY)
    } else {
        MOTION_OVERLAY_FROM_OPACITY
    };
    let start_tx: f32 = if was_visible {
        let (cur_tx, _, _): (f32, f32, f32) = read_node_transform_metrics(tree, panel);
        if from_offset_x < 0.0 {
            cur_tx.clamp(from_offset_x, 0.0)
        } else {
            cur_tx.clamp(0.0, from_offset_x)
        }
    } else {
        from_offset_x
    };
    tree.cancel_node_transitions(backdrop);
    tree.cancel_node_transitions(panel);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let style_mut: &mut Style = node.get_mut_style();
        let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
        let _: &mut PaintStyle = style_mut
            .get_mut_paint()
            .set_pointer_events(PointerEvents::Auto)
            .set_opacity(if reduced_motion { 1.0 } else { start_bg_op })
            .set_transform(Transform2D::default());
    }
    let dirty_all: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
    tree.mark_dirty(backdrop, dirty_all);
    if reduced_motion {
        snap_node_motion_rest(tree, panel);
        return;
    }
    if let Some(node) = tree.get_node_mut(panel) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(1.0)
            .set_transform(Transform2D::new(start_tx, 0.0, 1.0, 1.0, 0.0));
        tree.mark_dirty(panel, DIRTY_PAINT);
    }
    let bg_fade: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, start_bg_op, 1.0, MOTION_DRAWER_SECS, false);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_DEFAULT);
        item_val
    };
    tree.start_transition(bg_fade);
    let panel_slide: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::slide_fade(
            panel,
            Point::new(start_tx, 0.0),
            Point::new(0.0, 0.0),
            1.0,
            1.0,
            MOTION_DRAWER_SECS,
            false,
        );
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_DEFAULT);
        item_val
    };
    tree.start_transition(panel_slide);
}

/// Plays a symmetric `300ms EaseOutCubic` directional slide-out and backdrop fade when closing a side drawer, resuming cleanly from any live drag offset.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Sliding drawer panel node.
/// - `f32` - Destination off-screen horizontal offset in logical pixels (`-panel_width` for left drawer, `+panel_width` for right drawer).
/// - `bool` - When `true`, hides immediately (`0ms`) with zero active animations.
pub(crate) fn animate_drawer_exit(
    tree: &mut SceneTree,
    backdrop: NodeId,
    panel: NodeId,
    to_offset_x: f32,
    reduced_motion: bool,
) {
    if reduced_motion || !is_node_displayed(tree, backdrop) {
        hide_overlay_immediately(tree, backdrop, panel);
        return;
    }
    let cur_bg_op: f32 = read_node_opacity(tree, backdrop, 1.0);
    let (cur_tx, _, _): (f32, f32, f32) = read_node_transform_metrics(tree, panel);
    tree.clear_subtree_hover(backdrop);
    tree.cancel_subtree_transitions(backdrop);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        tree.mark_dirty(backdrop, DIRTY_PAINT);
    }
    let bg_out: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, cur_bg_op, 0.0, MOTION_DRAWER_EXIT_SECS, true);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
        item_val
    };
    tree.start_transition(bg_out);
    let panel_out: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::slide_fade(
            panel,
            Point::new(cur_tx, 0.0),
            Point::new(to_offset_x, 0.0),
            1.0,
            1.0,
            MOTION_DRAWER_EXIT_SECS,
            true,
        );
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
        item_val
    };
    tree.start_transition(panel_out);
}

/// Springs an open drawer or vertical bottom sheet smoothly back to its settled `(0, 0)` resting position after an incomplete drag or cancelled touch gesture.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Sliding drawer or bottom-sheet panel node.
/// - `bool` - When `true`, snaps immediately (`0ms`) without scheduling animation frames.
pub(crate) fn animate_drawer_snap_back(
    tree: &mut SceneTree,
    backdrop: NodeId,
    panel: NodeId,
    reduced_motion: bool,
) {
    if reduced_motion {
        snap_node_motion_rest(tree, backdrop);
        snap_node_motion_rest(tree, panel);
        return;
    }
    let cur_bg_op: f32 = read_node_opacity(tree, backdrop, 1.0);
    let (cur_tx, cur_ty, _): (f32, f32, f32) = read_node_transform_metrics(tree, panel);
    tree.cancel_node_transitions(backdrop);
    tree.cancel_node_transitions(panel);
    if cur_tx.abs() <= 0.5 && cur_ty.abs() <= 0.5 && (1.0 - cur_bg_op).abs() <= 0.01 {
        snap_node_motion_rest(tree, backdrop);
        snap_node_motion_rest(tree, panel);
        return;
    }
    let bg_back: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, cur_bg_op, 1.0, MOTION_DRAWER_SNAP_SECS, false);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_DEFAULT);
        item_val
    };
    tree.start_transition(bg_back);
    let panel_back: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::slide_fade(
            panel,
            Point::new(cur_tx, cur_ty),
            Point::new(0.0, 0.0),
            1.0,
            1.0,
            MOTION_DRAWER_SNAP_SECS,
            false,
        );
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_DEFAULT);
        item_val
    };
    tree.start_transition(panel_back);
}

/// Plays a symmetric vertical bottom-sheet entrance (`translateY: slide_h -> 0`) without scale distortion.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Sliding bottom-sheet panel node.
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub(crate) fn animate_bottom_sheet_enter(
    tree: &mut SceneTree,
    backdrop: NodeId,
    panel: NodeId,
    reduced_motion: bool,
) {
    let was_visible: bool = is_node_displayed(tree, backdrop) && is_node_displayed(tree, panel);
    let slide_y: f32 = compute_fullscreen_slide_distance(tree, backdrop, panel);
    let start_bg_op: f32 = if was_visible {
        read_node_opacity(tree, backdrop, MOTION_OVERLAY_FROM_OPACITY)
    } else {
        MOTION_OVERLAY_FROM_OPACITY
    };
    let start_ty: f32 = if was_visible {
        read_node_transform_metrics(tree, panel).1
    } else {
        slide_y
    };
    tree.cancel_node_transitions(backdrop);
    tree.cancel_node_transitions(panel);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let style_mut: &mut Style = node.get_mut_style();
        let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
        let _: &mut PaintStyle = style_mut
            .get_mut_paint()
            .set_pointer_events(PointerEvents::Auto);
    }
    if let Some(node) = tree.get_node_mut(panel) {
        let _: &mut LayoutStyle = node
            .get_mut_style()
            .get_mut_layout()
            .set_display(Display::Flex);
    }
    let dirty_all: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
    tree.mark_dirty(backdrop, dirty_all);
    if reduced_motion {
        snap_node_motion_rest(tree, backdrop);
        snap_node_motion_rest(tree, panel);
        tree.mark_dirty(panel, dirty_all);
        return;
    }
    if let Some(node) = tree.get_node_mut(backdrop) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(start_bg_op);
    }
    if let Some(node) = tree.get_node_mut(panel) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(1.0)
            .set_transform(Transform2D::new(0.0, start_ty, 1.0, 1.0, 0.0));
        tree.mark_dirty(panel, dirty_all);
    }
    let bg_in: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, start_bg_op, 1.0, MOTION_DRAWER_SECS, false);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_DEFAULT);
        item_val
    };
    tree.start_transition(bg_in);
    let panel_in: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::slide_fade(
            panel,
            Point::new(0.0, start_ty),
            Point::new(0.0, 0.0),
            1.0,
            1.0,
            MOTION_DRAWER_SECS,
            false,
        );
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_DEFAULT);
        item_val
    };
    tree.start_transition(panel_in);
}

/// Plays a symmetric vertical bottom-sheet exit (`translateY: cur_y -> slide_h`) hiding both backdrop and panel on completion.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Sliding bottom-sheet panel node.
/// - `bool` - When `true`, hides immediately (`0ms`) with zero active animations.
pub(crate) fn animate_bottom_sheet_exit(
    tree: &mut SceneTree,
    backdrop: NodeId,
    panel: NodeId,
    reduced_motion: bool,
) {
    if reduced_motion || !is_node_displayed(tree, backdrop) {
        hide_overlay_immediately(tree, backdrop, panel);
        return;
    }
    let slide_y: f32 = compute_fullscreen_slide_distance(tree, backdrop, panel);
    let cur_bg_op: f32 = read_node_opacity(tree, backdrop, 1.0);
    let (_, cur_ty, _): (f32, f32, f32) = read_node_transform_metrics(tree, panel);
    tree.clear_subtree_hover(backdrop);
    tree.cancel_subtree_transitions(backdrop);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        tree.mark_dirty(backdrop, DIRTY_PAINT);
    }
    let bg_out: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, cur_bg_op, 0.0, MOTION_DRAWER_EXIT_SECS, true);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
        item_val
    };
    tree.start_transition(bg_out);
    let panel_out: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::slide_fade(
            panel,
            Point::new(0.0, cur_ty),
            Point::new(0.0, slide_y),
            1.0,
            1.0,
            MOTION_DRAWER_EXIT_SECS,
            true,
        );
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
        item_val
    };
    tree.start_transition(panel_out);
}

/// Computes a responsive vertical slide distance in logical pixels from the live viewport height in `tree`.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree reference.
/// - `NodeId` - Full-screen portal backdrop node handle.
/// - `NodeId` - Full-screen overlay surface node handle.
///
/// # Returns
///
/// - `f32` - Clamped positive vertical slide distance in logical pixels (`[140px, 320px]`, fallback `220px`).
#[must_use]
fn compute_fullscreen_slide_distance(tree: &SceneTree, backdrop: NodeId, surface: NodeId) -> f32 {
    let root_h: f32 = tree
        .get_node(tree.get_root())
        .map(|node: &SceneNode| node.get_layout_box().get_bounds().get_height())
        .unwrap_or(0.0);
    let backdrop_h: f32 = tree
        .get_node(backdrop)
        .map(|node: &SceneNode| node.get_layout_box().get_bounds().get_height())
        .unwrap_or(0.0);
    let surface_h: f32 = tree
        .get_node(surface)
        .map(|node: &SceneNode| node.get_layout_box().get_bounds().get_height())
        .unwrap_or(0.0);
    let live_h: f32 = root_h.max(backdrop_h).max(surface_h);
    if live_h.is_finite() && live_h > 1.0 {
        (live_h * MOTION_FULLSCREEN_SLIDE_RATIO).clamp(
            MOTION_FULLSCREEN_SLIDE_MIN_PX,
            MOTION_FULLSCREEN_SLIDE_MAX_PX,
        )
    } else {
        MOTION_FULLSCREEN_ENTER_Y_PX
    }
}

/// Plays a smooth `360ms EaseOutQuint` vertical slide-up, subtle `0.97 -> 1.0` scale, and fade-in entrance for edge-to-edge full-screen overlays such as Voice Call and Mobile Code Viewer.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Full-screen portal container node.
/// - `NodeId` - Edge-to-edge overlay surface node.
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub(crate) fn animate_fullscreen_sheet_enter(
    tree: &mut SceneTree,
    backdrop: NodeId,
    surface: NodeId,
    reduced_motion: bool,
) {
    let slide_y: f32 = compute_fullscreen_slide_distance(tree, backdrop, surface);
    let was_visible: bool = is_node_displayed(tree, backdrop) && is_node_displayed(tree, surface);
    let start_bg_op: f32 = if was_visible {
        read_node_opacity(tree, backdrop, MOTION_FULLSCREEN_FROM_OPACITY)
    } else {
        MOTION_FULLSCREEN_FROM_OPACITY
    };
    let start_surface_op: f32 = if was_visible {
        read_node_opacity(tree, surface, MOTION_FULLSCREEN_FROM_OPACITY)
    } else {
        MOTION_FULLSCREEN_FROM_OPACITY
    };
    let (start_ty, start_sc): (f32, f32) = if was_visible {
        let (_, cur_ty, cur_sc): (f32, f32, f32) = read_node_transform_metrics(tree, surface);
        (
            cur_ty.clamp(0.0, slide_y),
            cur_sc.clamp(MOTION_FULLSCREEN_FROM_SCALE, 1.0),
        )
    } else {
        (slide_y, MOTION_FULLSCREEN_FROM_SCALE)
    };
    tree.cancel_node_transitions(backdrop);
    tree.cancel_node_transitions(surface);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let style_mut: &mut Style = node.get_mut_style();
        let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
        let _: &mut PaintStyle = style_mut
            .get_mut_paint()
            .set_pointer_events(PointerEvents::Auto)
            .set_opacity(if reduced_motion { 1.0 } else { start_bg_op })
            .set_transform(Transform2D::default());
    }
    if let Some(node) = tree.get_node_mut(surface) {
        let _: &mut LayoutStyle = node
            .get_mut_style()
            .get_mut_layout()
            .set_display(Display::Flex);
    }
    let dirty_all: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
    tree.mark_dirty(backdrop, dirty_all);
    if reduced_motion {
        snap_node_motion_rest(tree, surface);
        tree.mark_dirty(surface, dirty_all);
        return;
    }
    if let Some(node) = tree.get_node_mut(surface) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(start_surface_op)
            .set_transform(Transform2D::new(0.0, start_ty, start_sc, start_sc, 0.0));
        tree.mark_dirty(surface, dirty_all);
    }
    let bg_fade: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, start_bg_op, 1.0, MOTION_FULLSCREEN_SECS, false);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_DEFAULT);
        item_val
    };
    tree.start_transition(bg_fade);
    let sheet_enter: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(surface);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_FULLSCREEN_SECS)
            .set_easing(MOTION_EASE_DEFAULT)
            .set_from_opacity(start_surface_op)
            .set_to_opacity(1.0)
            .set_from_ty(start_ty)
            .set_to_ty(0.0)
            .set_from_scale(start_sc)
            .set_to_scale(1.0);
        item_val
    };
    tree.start_transition(sheet_enter);
}

/// Plays a smooth `300ms EaseOutCubic` vertical slide-down, subtle `1.0 -> 0.97` scale, and fade-out dismiss transition for edge-to-edge full-screen overlays, hiding both backdrop and surface only upon completion.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Full-screen portal container node.
/// - `NodeId` - Edge-to-edge overlay surface node.
/// - `bool` - When `true`, hides immediately (`0ms`) with zero active animations.
pub(crate) fn animate_fullscreen_sheet_exit(
    tree: &mut SceneTree,
    backdrop: NodeId,
    surface: NodeId,
    reduced_motion: bool,
) {
    if reduced_motion || !is_node_displayed(tree, backdrop) {
        hide_overlay_immediately(tree, backdrop, surface);
        return;
    }
    let slide_y: f32 = compute_fullscreen_slide_distance(tree, backdrop, surface);
    let cur_bg_op: f32 = read_node_opacity(tree, backdrop, 1.0);
    let cur_surface_op: f32 = read_node_opacity(tree, surface, 1.0);
    let (_, cur_ty, cur_sc): (f32, f32, f32) = read_node_transform_metrics(tree, surface);
    tree.clear_subtree_hover(backdrop);
    tree.cancel_subtree_transitions(backdrop);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        tree.mark_dirty(backdrop, DIRTY_PAINT);
    }
    let bg_out: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, cur_bg_op, 0.0, MOTION_FULLSCREEN_EXIT_SECS, true);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
        item_val
    };
    tree.start_transition(bg_out);
    let sheet_out: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(surface);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_FULLSCREEN_EXIT_SECS)
            .set_easing(MOTION_EASE_EXIT)
            .set_from_opacity(cur_surface_op)
            .set_to_opacity(0.0)
            .set_from_ty(cur_ty)
            .set_to_ty(slide_y)
            .set_from_scale(cur_sc)
            .set_to_scale(MOTION_FULLSCREEN_FROM_SCALE)
            .set_hide_on_complete(true);
        item_val
    };
    tree.start_transition(sheet_out);
}

/// Plays a unified `220ms EaseOutQuint` fade and `10px` upward settle for floating revealed pills and banners.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Newly revealed or expanded section node.
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub(crate) fn animate_reveal_section(tree: &mut SceneTree, node: NodeId, reduced_motion: bool) {
    tree.cancel_node_transitions(node);
    if let Some(scene_node) = tree.get_node_mut(node) {
        let style_mut: &mut Style = scene_node.get_mut_style();
        let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
        let _: &mut PaintStyle = style_mut
            .get_mut_paint()
            .set_pointer_events(PointerEvents::Auto);
    }
    let dirty_all: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
    if reduced_motion {
        snap_node_motion_rest(tree, node);
        tree.mark_dirty(node, dirty_all);
        return;
    }
    if let Some(scene_node) = tree.get_node_mut(node) {
        let _: &mut PaintStyle = scene_node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(MOTION_OVERLAY_FROM_OPACITY)
            .set_transform(Transform2D::new(0.0, MOTION_REVEAL_Y_PX, 1.0, 1.0, 0.0));
        tree.mark_dirty(node, dirty_all);
    }
    let transition: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(node);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_REVEAL_SECS)
            .set_easing(MOTION_EASE_DEFAULT)
            .set_from_opacity(MOTION_OVERLAY_FROM_OPACITY)
            .set_to_opacity(1.0)
            .set_from_ty(MOTION_REVEAL_Y_PX)
            .set_to_ty(0.0);
        item_val
    };
    tree.start_transition(transition);
}

/// Plays a symmetric `220ms EaseOutCubic` fade-out and `10px` downward exit mirroring [`animate_reveal_section`], immediately releasing pointer capture and hiding `node` on completion.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Collapsing or closing section node.
/// - `bool` - When `true`, hides immediately (`0ms`) with zero active animations.
pub(crate) fn animate_reveal_exit(tree: &mut SceneTree, node: NodeId, reduced_motion: bool) {
    if reduced_motion || !is_node_displayed(tree, node) {
        tree.clear_subtree_hover(node);
        tree.cancel_node_transitions(node);
        if let Some(scene_node) = tree.get_node_mut(node) {
            let style_mut: &mut Style = scene_node.get_mut_style();
            let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::None);
            let _: &mut PaintStyle = style_mut
                .get_mut_paint()
                .set_pointer_events(PointerEvents::None)
                .set_opacity(0.0)
                .set_transform(Transform2D::default());
            let dirty_all: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
            tree.mark_dirty(node, dirty_all);
        }
        return;
    }
    let cur_op: f32 = read_node_opacity(tree, node, 1.0);
    let (cur_tx, cur_ty, _): (f32, f32, f32) = read_node_transform_metrics(tree, node);
    tree.clear_subtree_hover(node);
    tree.cancel_node_transitions(node);
    if let Some(scene_node) = tree.get_node_mut(node) {
        let _: &mut PaintStyle = scene_node
            .get_mut_style()
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        tree.mark_dirty(node, DIRTY_PAINT);
    }
    let transition: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(node);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_REVEAL_SECS)
            .set_easing(MOTION_EASE_EXIT)
            .set_from_opacity(cur_op)
            .set_to_opacity(0.0)
            .set_from_tx(cur_tx)
            .set_to_tx(0.0)
            .set_from_ty(cur_ty)
            .set_to_ty(MOTION_REVEAL_Y_PX)
            .set_hide_on_complete(true);
        item_val
    };
    tree.start_transition(transition);
}

/// Plays a crisp `300ms EaseOutQuint` fade, subtle `0.96 -> 1.0` scale, and `-8px -> 0` entrance for floating overflow and context-menu popovers (`ui-standards.md` §1.2).
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Transparent full-screen dismissal backdrop portal node.
/// - `NodeId` - Floating popover menu card node.
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub(crate) fn animate_popover_enter(
    tree: &mut SceneTree,
    backdrop: NodeId,
    card: NodeId,
    reduced_motion: bool,
) {
    let was_visible: bool = is_node_displayed(tree, backdrop) && is_node_displayed(tree, card);
    let start_op: f32 = if was_visible {
        read_node_opacity(tree, card, MOTION_OVERLAY_FROM_OPACITY)
    } else {
        MOTION_OVERLAY_FROM_OPACITY
    };
    let (start_tx, start_ty, start_sc): (f32, f32, f32) = if was_visible {
        let (tx, ty, sc): (f32, f32, f32) = read_node_transform_metrics(tree, card);
        (tx, ty, sc.clamp(0.5, 1.0))
    } else {
        (0.0, MOTION_POPOVER_OFFSET_Y_PX, MOTION_POPOVER_FROM_SCALE)
    };
    tree.cancel_node_transitions(backdrop);
    tree.cancel_node_transitions(card);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let style_mut: &mut Style = node.get_mut_style();
        let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
        let _: &mut PaintStyle = style_mut
            .get_mut_paint()
            .set_pointer_events(PointerEvents::Auto)
            .set_opacity(1.0)
            .set_transform(Transform2D::default());
    }
    if let Some(node) = tree.get_node_mut(card) {
        let style_mut: &mut Style = node.get_mut_style();
        let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
        let _: &mut PaintStyle = style_mut
            .get_mut_paint()
            .set_pointer_events(PointerEvents::Auto);
    }
    let dirty_all: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
    tree.mark_dirty(backdrop, dirty_all);
    if reduced_motion {
        snap_node_motion_rest(tree, card);
        tree.mark_dirty(card, dirty_all);
        return;
    }
    if let Some(node) = tree.get_node_mut(card) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(start_op)
            .set_transform(Transform2D::new(
                start_tx, start_ty, start_sc, start_sc, 0.0,
            ));
        tree.mark_dirty(card, dirty_all);
    }
    let card_in: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(card);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_POPOVER_SECS)
            .set_easing(MOTION_EASE_ENTER)
            .set_from_opacity(start_op)
            .set_to_opacity(1.0)
            .set_from_tx(start_tx)
            .set_to_tx(0.0)
            .set_from_ty(start_ty)
            .set_to_ty(0.0)
            .set_from_scale(start_sc)
            .set_to_scale(1.0);
        item_val
    };
    tree.start_transition(card_in);
}

/// Plays a symmetric `300ms EaseOutCubic` fade-out, subtle `1.0 -> 0.96` scale, and `0 -> -8px` dismiss transition for floating overflow and context-menu popovers, holding the transparent parent backdrop at `opacity = 1.0` so `card` never double-fades and hiding both on completion.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Transparent full-screen dismissal backdrop portal node.
/// - `NodeId` - Floating popover menu card node.
/// - `bool` - When `true`, hides immediately (`0ms`) with zero active animations.
pub(crate) fn animate_popover_exit(
    tree: &mut SceneTree,
    backdrop: NodeId,
    card: NodeId,
    reduced_motion: bool,
) {
    if reduced_motion || !is_node_displayed(tree, backdrop) {
        hide_overlay_immediately(tree, backdrop, card);
        return;
    }
    let cur_op: f32 = read_node_opacity(tree, card, 1.0);
    let (cur_tx, cur_ty, cur_sc): (f32, f32, f32) = read_node_transform_metrics(tree, card);
    let clamped_sc: f32 = cur_sc.clamp(0.5, 1.0);
    tree.clear_subtree_hover(backdrop);
    tree.cancel_subtree_transitions(backdrop);
    if let Some(node) = tree.get_node_mut(backdrop) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None)
            .set_opacity(1.0);
        tree.mark_dirty(backdrop, DIRTY_PAINT);
    }
    if let Some(node) = tree.get_node_mut(card) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        tree.mark_dirty(card, DIRTY_PAINT);
    }
    let bg_hold: NodeTransition = {
        let mut item_val: NodeTransition =
            NodeTransition::fade(backdrop, 1.0, 1.0, MOTION_POPOVER_SECS, true);
        let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
        item_val
    };
    tree.start_transition(bg_hold);
    let card_out: NodeTransition = {
        let mut item_val: NodeTransition = NodeTransition::for_node(card);
        let _: &mut NodeTransition = item_val
            .set_duration(MOTION_POPOVER_SECS)
            .set_easing(MOTION_EASE_EXIT)
            .set_from_opacity(cur_op)
            .set_to_opacity(0.0)
            .set_from_tx(cur_tx)
            .set_to_tx(0.0)
            .set_from_ty(cur_ty)
            .set_to_ty(MOTION_POPOVER_OFFSET_Y_PX)
            .set_from_scale(clamped_sc)
            .set_to_scale(MOTION_POPOVER_FROM_SCALE)
            .set_hide_on_complete(true);
        item_val
    };
    tree.start_transition(card_out);
}

/// Plays a symmetric `300ms` floating portal popover enter or exit transition (`MOTION_EASE_ENTER` / `MOTION_EASE_EXIT`, `0.96 <-> 1.0` scale, directional vertical glide) on a single `Position::Fixed` portal node.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Floating portal node handle (`slash_host`, `plus_menu_host`, `model_picker_host`).
/// - `bool` - `true` to animate open, `false` to animate closed with `hide_on_complete = true`.
/// - `f32` - Signed vertical offset in logical pixels (`-8px` for top-anchored popovers, `+8px` for bottom-anchored composer popovers).
/// - `bool` - When `true`, settles instantaneously (`0ms`) without scheduling animation frames.
pub(crate) fn animate_floating_portal_popover(
    tree: &mut SceneTree,
    portal: NodeId,
    open: bool,
    offset_y: f32,
    reduced_motion: bool,
) {
    let dirty_all: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
    if open {
        let was_visible: bool = is_node_displayed(tree, portal);
        let start_op: f32 = if was_visible {
            read_node_opacity(tree, portal, MOTION_OVERLAY_FROM_OPACITY)
        } else {
            MOTION_OVERLAY_FROM_OPACITY
        };
        let (start_tx, start_ty, start_sc): (f32, f32, f32) = if was_visible {
            let (tx, ty, sc): (f32, f32, f32) = read_node_transform_metrics(tree, portal);
            (tx, ty, sc.clamp(0.5, 1.0))
        } else {
            (0.0, offset_y, MOTION_POPOVER_FROM_SCALE)
        };
        tree.cancel_node_transitions(portal);
        if let Some(node) = tree.get_node_mut(portal) {
            let st_mut: &mut Style = node.get_mut_style();
            let _: &mut LayoutStyle = st_mut.get_mut_layout().set_display(Display::Flex);
            let _: &mut PaintStyle = st_mut
                .get_mut_paint()
                .set_pointer_events(PointerEvents::Auto);
        }
        if reduced_motion {
            snap_node_motion_rest(tree, portal);
            tree.mark_dirty(portal, dirty_all);
            return;
        }
        if let Some(node) = tree.get_node_mut(portal) {
            let _: &mut PaintStyle = node
                .get_mut_style()
                .get_mut_paint()
                .set_opacity(start_op)
                .set_transform(Transform2D::new(
                    start_tx, start_ty, start_sc, start_sc, 0.0,
                ));
        }
        tree.mark_dirty(portal, dirty_all);
        let pop_in: NodeTransition = {
            let mut item_val: NodeTransition = NodeTransition::for_node(portal);
            let _: &mut NodeTransition = item_val
                .set_duration(MOTION_POPOVER_SECS)
                .set_easing(MOTION_EASE_ENTER)
                .set_from_opacity(start_op)
                .set_to_opacity(1.0)
                .set_from_tx(start_tx)
                .set_to_tx(0.0)
                .set_from_ty(start_ty)
                .set_to_ty(0.0)
                .set_from_scale(start_sc)
                .set_to_scale(1.0);
            item_val
        };
        tree.start_transition(pop_in);
    } else {
        let was_visible: bool = is_node_displayed(tree, portal);
        tree.clear_subtree_hover(portal);
        tree.cancel_node_transitions(portal);
        if reduced_motion || !was_visible {
            if let Some(node) = tree.get_node_mut(portal) {
                let st_mut: &mut Style = node.get_mut_style();
                let _: &mut LayoutStyle = st_mut.get_mut_layout().set_display(Display::None);
                let _: &mut PaintStyle = st_mut
                    .get_mut_paint()
                    .set_pointer_events(PointerEvents::None)
                    .set_opacity(1.0)
                    .set_transform(Transform2D::default());
                tree.mark_dirty(portal, dirty_all);
            }
            return;
        }
        let cur_op: f32 = read_node_opacity(tree, portal, 1.0);
        let (cur_tx, cur_ty, cur_sc): (f32, f32, f32) = read_node_transform_metrics(tree, portal);
        let clamped_sc: f32 = cur_sc.clamp(0.5, 1.0);
        if let Some(node) = tree.get_node_mut(portal) {
            let _: &mut PaintStyle = node
                .get_mut_style()
                .get_mut_paint()
                .set_pointer_events(PointerEvents::None);
            tree.mark_dirty(portal, DIRTY_PAINT);
        }
        let pop_out: NodeTransition = {
            let mut item_val: NodeTransition = NodeTransition::for_node(portal);
            let _: &mut NodeTransition = item_val
                .set_duration(MOTION_POPOVER_SECS)
                .set_easing(MOTION_EASE_EXIT)
                .set_from_opacity(cur_op)
                .set_to_opacity(0.0)
                .set_from_tx(cur_tx)
                .set_to_tx(0.0)
                .set_from_ty(cur_ty)
                .set_to_ty(offset_y)
                .set_from_scale(clamped_sc)
                .set_to_scale(MOTION_POPOVER_FROM_SCALE)
                .set_hide_on_complete(true);
            item_val
        };
        tree.start_transition(pop_out);
    }
}

/// Smoothly hides or reveals a floating chrome bar (`header_wrap`, `inspector_host`, `composer_dock`) using slide + opacity transitions while respecting `reduced_motion` and caller-specified visible `PointerEvents`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Live mutable scene tree.
/// - `NodeId` - Floating chrome bar node handle.
/// - `bool` - `true` to slide out and hide, `false` to slide back in and show.
/// - `f32` - Signed vertical off-screen slide offset in logical pixels (negative slides upward, positive slides downward).
/// - `bool` - When `true`, snaps immediately (`0ms`) without scheduling transition frames.
/// - `PointerEvents` - Pointer-event mode applied when visible (`PointerEvents::None` for pass-through portals).
pub(crate) fn animate_chrome_bar_visibility_with_pointer(
    tree: &mut SceneTree,
    node: NodeId,
    hidden: bool,
    fallback_slide_dy: f32,
    reduced_motion: bool,
    visible_pointer_events: PointerEvents,
) {
    let dirty_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
    let dirty_all: u16 = dirty_sub | DIRTY_PAINT;
    let measured_h: f32 = tree
        .get_node(node)
        .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_bounds().get_height())
        .unwrap_or(0.0);
    let sign: f32 = if fallback_slide_dy < 0.0 { -1.0 } else { 1.0 };
    let slide_dist: f32 = if measured_h.is_finite() && measured_h > 1.0 {
        measured_h + 12.0
    } else {
        fallback_slide_dy.abs().max(24.0)
    };
    let target_off_y: f32 = sign * slide_dist;
    let parent_opt: Option<NodeId> = tree
        .get_node(node)
        .and_then(|scene_node: &SceneNode| scene_node.parent_id());
    if reduced_motion {
        tree.cancel_node_transitions(node);
        let desired_display: Display = if hidden { Display::None } else { Display::Flex };
        let desired_ptr: PointerEvents = if hidden {
            PointerEvents::None
        } else {
            visible_pointer_events
        };
        if let Some(scene_node) = tree.get_node_mut(node) {
            let style_mut: &mut Style = scene_node.get_mut_style();
            let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(desired_display);
            let _: &mut PaintStyle = style_mut
                .get_mut_paint()
                .set_pointer_events(desired_ptr)
                .set_opacity(if hidden { 0.0 } else { 1.0 })
                .set_transform(if hidden {
                    Transform2D::new(0.0, target_off_y, 1.0, 1.0, 0.0)
                } else {
                    Transform2D::default()
                });
        }
        tree.mark_dirty(node, dirty_all);
        if let Some(parent_id) = parent_opt {
            tree.mark_dirty(parent_id, dirty_all);
        }
        return;
    }
    let was_displayed: bool = is_node_displayed(tree, node);
    if hidden {
        if !was_displayed {
            tree.cancel_node_transitions(node);
            if let Some(scene_node) = tree.get_node_mut(node) {
                let _: &mut PaintStyle = scene_node
                    .get_mut_style()
                    .get_mut_paint()
                    .set_pointer_events(PointerEvents::None)
                    .set_opacity(0.0)
                    .set_transform(Transform2D::new(0.0, target_off_y, 1.0, 1.0, 0.0));
                tree.mark_dirty(node, DIRTY_PAINT);
            }
            return;
        }
        let cur_op: f32 = read_node_opacity(tree, node, 1.0);
        let (_, cur_ty, _): (f32, f32, f32) = read_node_transform_metrics(tree, node);
        tree.clear_subtree_hover(node);
        tree.cancel_node_transitions(node);
        if let Some(scene_node) = tree.get_node_mut(node) {
            let style_mut: &mut Style = scene_node.get_mut_style();
            let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
            let _: &mut PaintStyle = style_mut
                .get_mut_paint()
                .set_pointer_events(PointerEvents::None)
                .set_opacity(cur_op)
                .set_transform(Transform2D::new(0.0, cur_ty, 1.0, 1.0, 0.0));
        }
        tree.mark_dirty(node, dirty_all);
        let hide_tx: NodeTransition = {
            let mut item_val: NodeTransition = NodeTransition::slide_fade(
                node,
                Point::new(0.0, cur_ty),
                Point::new(0.0, target_off_y),
                cur_op,
                0.0,
                MOTION_CHROME_HIDE_SECS,
                true,
            );
            let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_EXIT);
            item_val
        };
        tree.start_transition(hide_tx);
    } else {
        let start_op: f32 = if was_displayed {
            read_node_opacity(tree, node, 0.0)
        } else {
            0.0
        };
        let start_ty: f32 = if was_displayed {
            let (_, cur_ty, _): (f32, f32, f32) = read_node_transform_metrics(tree, node);
            cur_ty
        } else {
            target_off_y
        };
        tree.cancel_node_transitions(node);
        if let Some(scene_node) = tree.get_node_mut(node) {
            let style_mut: &mut Style = scene_node.get_mut_style();
            let _: &mut LayoutStyle = style_mut.get_mut_layout().set_display(Display::Flex);
            let _: &mut PaintStyle = style_mut
                .get_mut_paint()
                .set_pointer_events(visible_pointer_events)
                .set_opacity(start_op)
                .set_transform(Transform2D::new(0.0, start_ty, 1.0, 1.0, 0.0));
        }
        tree.mark_dirty(node, dirty_all);
        if let Some(parent_id) = parent_opt {
            tree.mark_dirty(parent_id, dirty_all);
        }
        let show_tx: NodeTransition = {
            let mut item_val: NodeTransition = NodeTransition::slide_fade(
                node,
                Point::new(0.0, start_ty),
                Point::new(0.0, 0.0),
                start_op,
                1.0,
                MOTION_CHROME_SHOW_SECS,
                false,
            );
            let _: &mut NodeTransition = item_val.set_easing(MOTION_EASE_ENTER);
            item_val
        };
        tree.start_transition(show_tx);
    }
}

/// Smoothly hides or reveals an interactive floating chrome bar (`header_wrap`, `composer_dock`) using slide + opacity transitions while respecting `reduced_motion`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Live mutable scene tree.
/// - `NodeId` - Floating chrome bar node handle.
/// - `bool` - `true` to slide out and hide, `false` to slide back in and show.
/// - `f32` - Signed vertical off-screen slide offset in logical pixels (negative slides upward, positive slides downward).
/// - `bool` - When `true`, snaps immediately (`0ms`) without scheduling transition frames.
pub(crate) fn animate_chrome_bar_visibility(
    tree: &mut SceneTree,
    node: NodeId,
    hidden: bool,
    fallback_slide_dy: f32,
    reduced_motion: bool,
) {
    animate_chrome_bar_visibility_with_pointer(
        tree,
        node,
        hidden,
        fallback_slide_dy,
        reduced_motion,
        PointerEvents::Auto,
    );
}
