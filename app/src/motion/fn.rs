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
pub fn is_app_reduced_motion(state: &AgentClientState) -> bool {
    state.get_reduced_motion().get_untracked() || is_reduced_motion()
}

/// Resets opacity and 2D transform to settled identity values and cancels any active transitions on `node`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Target scene node to snap cleanly to rest state.
pub fn snap_node_motion_rest(tree: &mut SceneTree, node: NodeId) {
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

/// Applies a crisp `120ms EaseOutCubic` micro-interaction feedback pulse to an interactive button, card, or tab.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Interactive target node handle.
/// - `bool` - When `true`, snaps immediately without scheduling any animation frames.
pub fn attach_micro_transition(tree: &mut SceneTree, node: NodeId, reduced_motion: bool) {
    if reduced_motion {
        snap_node_motion_rest(tree, node);
        return;
    }
    tree.cancel_node_transitions(node);
    let transition: NodeTransition = NodeTransition::for_node(node)
        .with_duration(APP_MOTION_MICRO_SECS)
        .with_easing(MOTION_EASE_DEFAULT)
        .with_opacity(MOTION_MICRO_FROM_OPACITY, 1.0);
    tree.start_transition(transition);
}

/// Plays a unified `150ms EaseOutCubic` fade and `4px` upward settle transition when switching center stage views.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Incoming center view container node.
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub fn animate_center_view_enter(tree: &mut SceneTree, container: NodeId, reduced_motion: bool) {
    if reduced_motion {
        snap_node_motion_rest(tree, container);
        return;
    }
    tree.cancel_node_transitions(container);
    let transition: NodeTransition = NodeTransition::for_node(container)
        .with_duration(MOTION_VIEW_SECS)
        .with_easing(MOTION_EASE_DEFAULT)
        .with_opacity(MOTION_SURFACE_FROM_OPACITY, 1.0)
        .with_offset(
            Point::new(0.0, MOTION_VIEW_ENTER_Y_PX),
            Point::new(0.0, 0.0),
        );
    tree.start_transition(transition);
}

/// Plays a unified `180ms EaseOutCubic` backdrop fade and dialog card upward settle when opening a modal or Command Palette.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Modal dialog surface card node.
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub fn animate_modal_enter(
    tree: &mut SceneTree,
    backdrop: NodeId,
    dialog: NodeId,
    reduced_motion: bool,
) {
    tree.cancel_subtree_transitions(backdrop);
    if reduced_motion {
        snap_node_motion_rest(tree, backdrop);
        snap_node_motion_rest(tree, dialog);
        return;
    }
    snap_node_motion_rest(tree, backdrop);
    let dialog_enter: NodeTransition = NodeTransition::for_node(dialog)
        .with_duration(MOTION_MODAL_SECS)
        .with_easing(MOTION_EASE_DEFAULT)
        .with_opacity(MOTION_SURFACE_FROM_OPACITY, 1.0)
        .with_offset(
            Point::new(0.0, MOTION_MODAL_ENTER_Y_PX),
            Point::new(0.0, 0.0),
        )
        .with_scale(MOTION_MODAL_FROM_SCALE, 1.0);
    tree.start_transition(dialog_enter);
}

/// Plays a unified `200ms EaseOutCubic` backdrop fade and directional horizontal slide-in for left/right drawers.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Sliding drawer panel node.
/// - `f32` - Initial horizontal offset in logical pixels (`-280.0` for left drawer, `+280.0` for right drawer).
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub fn animate_drawer_enter(
    tree: &mut SceneTree,
    backdrop: NodeId,
    panel: NodeId,
    from_offset_x: f32,
    reduced_motion: bool,
) {
    tree.cancel_subtree_transitions(backdrop);
    if reduced_motion {
        snap_node_motion_rest(tree, backdrop);
        snap_node_motion_rest(tree, panel);
        return;
    }
    snap_node_motion_rest(tree, backdrop);
    let panel_slide: NodeTransition = NodeTransition::for_node(panel)
        .with_duration(MOTION_DRAWER_SECS)
        .with_easing(MOTION_EASE_DEFAULT)
        .with_opacity(1.0, 1.0)
        .with_offset(Point::new(from_offset_x, 0.0), Point::new(0.0, 0.0));
    tree.start_transition(panel_slide);
}

/// Plays a unified `150ms EaseOutCubic` fade and `4px` upward settle for expandable panels, drawers, and revealed cards.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Newly revealed or expanded section node.
/// - `bool` - When `true`, snaps immediately (`0ms`) with zero active animations.
pub fn animate_reveal_section(tree: &mut SceneTree, node: NodeId, reduced_motion: bool) {
    if reduced_motion {
        snap_node_motion_rest(tree, node);
        return;
    }
    tree.cancel_node_transitions(node);
    let transition: NodeTransition = NodeTransition::for_node(node)
        .with_duration(MOTION_REVEAL_SECS)
        .with_easing(MOTION_EASE_DEFAULT)
        .with_opacity(MOTION_SURFACE_FROM_OPACITY, 1.0)
        .with_offset(Point::new(0.0, MOTION_REVEAL_Y_PX), Point::new(0.0, 0.0));
    tree.start_transition(transition);
}

/// Cancels any active transitions inside `backdrop` and restores both `backdrop` and `surface` cleanly to settled identity paint state.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Portal backdrop mask node.
/// - `NodeId` - Inner modal dialog or drawer panel surface node.
pub fn reset_overlay_motion(tree: &mut SceneTree, backdrop: NodeId, surface: NodeId) {
    tree.cancel_subtree_transitions(backdrop);
    snap_node_motion_rest(tree, backdrop);
    snap_node_motion_rest(tree, surface);
}
