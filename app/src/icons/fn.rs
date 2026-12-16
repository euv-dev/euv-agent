use super::*;

/// Computes the centered `24x24` optical icon grid transform `(ox, oy, unit)` and unified stroke width inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding rectangle.
///
/// # Returns
///
/// - `((f32, f32, f32), f32)` - Tuple containing the `(origin_x, origin_y, unit_scale)` grid transform and clamped stroke width.
#[must_use]
fn icon_grid_metrics(bounds: Rect) -> ((f32, f32, f32), f32) {
    let width_val: f32 = bounds.get_width().max(ICON_MIN_BOUNDS_PX);
    let height_val: f32 = bounds.get_height().max(ICON_MIN_BOUNDS_PX);
    let side: f32 = width_val.min(height_val);
    let ox: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let oy: f32 = bounds.get_y() + (height_val - side) * 0.5;
    let unit: f32 = side / ICON_GRID_UNITS;
    let stroke_w: f32 = (side * ICON_STROKE_RATIO).clamp(ICON_STROKE_MIN_PX, ICON_STROKE_MAX_PX);
    ((ox, oy, unit), stroke_w)
}

/// Maps a point in the `24x24` optical grid into logical screen space.
///
/// # Arguments
///
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `f32` - Normalized X coordinate in `[0.0, 24.0]`.
/// - `f32` - Normalized Y coordinate in `[0.0, 24.0]`.
///
/// # Returns
///
/// - `Point` - Logical screen-space coordinate.
#[must_use]
fn icon_pt(grid: (f32, f32, f32), gx: f32, gy: f32) -> Point {
    Point::new(grid.0 + gx * grid.2, grid.1 + gy * grid.2)
}

/// Maps a rectangle `(x, y, width, height)` in the `24x24` optical grid into logical screen space.
///
/// # Arguments
///
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `(f32, f32, f32, f32)` - Normalized rectangle `(x, y, width, height)`.
///
/// # Returns
///
/// - `Rect` - Logical screen-space rectangle.
#[must_use]
fn icon_rect(grid: (f32, f32, f32), box_xywh: (f32, f32, f32, f32)) -> Rect {
    Rect::new(
        grid.0 + box_xywh.0 * grid.2,
        grid.1 + box_xywh.1 * grid.2,
        box_xywh.2 * grid.2,
        box_xywh.3 * grid.2,
    )
}

/// Emits a single anti-aliased round-cap SDF stroke segment between two `24x24` grid points.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `(f32, f32)` - Start grid coordinates `(x, y)`.
/// - `(f32, f32)` - End grid coordinates `(x, y)`.
/// - `(Color, f32)` - Stroke color and width in logical pixels.
fn icon_seg(
    dl: &mut DisplayList,
    grid: (f32, f32, f32),
    start_pt: (f32, f32),
    end_pt: (f32, f32),
    paint: (Color, f32),
) {
    dl.push(DrawCommand::Line {
        from: icon_pt(grid, start_pt.0, start_pt.1),
        to: icon_pt(grid, end_pt.0, end_pt.1),
        color: paint.0,
        width: paint.1,
    });
}

/// Emits a continuous round-join polyline across `pts` in the `24x24` optical grid.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `&[(f32, f32)]` - Ordered sequence of grid vertices.
/// - `bool` - Whether to connect the final vertex back to the first vertex.
/// - `(Color, f32)` - Stroke color and width in logical pixels.
fn icon_polyline(
    dl: &mut DisplayList,
    grid: (f32, f32, f32),
    pts: &[(f32, f32)],
    closed: bool,
    paint: (Color, f32),
) {
    if pts.len() < 2 {
        return;
    }
    for pair in pts.windows(2) {
        icon_seg(dl, grid, pair[0], pair[1], paint);
    }
    if closed {
        icon_seg(dl, grid, pts[pts.len() - 1], pts[0], paint);
    }
}

/// Evaluates and emits a smooth quadratic Bezier curve with round-join capsule segments.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `[(f32, f32); 3]` - Control points `[p0, ctrl, p2]` in `24x24` grid coordinates.
/// - `usize` - Number of uniform curve subdivisions.
/// - `(Color, f32)` - Stroke color and width in logical pixels.
fn icon_quad(
    dl: &mut DisplayList,
    grid: (f32, f32, f32),
    pts: [(f32, f32); 3],
    steps: usize,
    paint: (Color, f32),
) {
    let count: usize = steps.max(2);
    let mut prev: (f32, f32) = pts[0];
    for step in 1..=count {
        let t_val: f32 = (step as f32) / (count as f32);
        let inv_t: f32 = 1.0 - t_val;
        let gx: f32 =
            inv_t * inv_t * pts[0].0 + 2.0 * inv_t * t_val * pts[1].0 + t_val * t_val * pts[2].0;
        let gy: f32 =
            inv_t * inv_t * pts[0].1 + 2.0 * inv_t * t_val * pts[1].1 + t_val * t_val * pts[2].1;
        let next: (f32, f32) = (gx, gy);
        icon_seg(dl, grid, prev, next, paint);
        prev = next;
    }
}

/// Evaluates and emits a smooth cubic Bezier curve with round-join capsule segments.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `[(f32, f32); 4]` - Control points `[p0, c1, c2, p3]` in `24x24` grid coordinates.
/// - `usize` - Number of uniform curve subdivisions.
/// - `(Color, f32)` - Stroke color and width in logical pixels.
fn icon_cubic(
    dl: &mut DisplayList,
    grid: (f32, f32, f32),
    pts: [(f32, f32); 4],
    steps: usize,
    paint: (Color, f32),
) {
    let count: usize = steps.max(3);
    let mut prev: (f32, f32) = pts[0];
    for step in 1..=count {
        let t_val: f32 = (step as f32) / (count as f32);
        let inv_t: f32 = 1.0 - t_val;
        let inv_t2: f32 = inv_t * inv_t;
        let t2: f32 = t_val * t_val;
        let b0: f32 = inv_t2 * inv_t;
        let b1: f32 = 3.0 * inv_t2 * t_val;
        let b2: f32 = 3.0 * inv_t * t2;
        let b3: f32 = t2 * t_val;
        let gx: f32 = b0 * pts[0].0 + b1 * pts[1].0 + b2 * pts[2].0 + b3 * pts[3].0;
        let gy: f32 = b0 * pts[0].1 + b1 * pts[1].1 + b2 * pts[2].1 + b3 * pts[3].1;
        let next: (f32, f32) = (gx, gy);
        icon_seg(dl, grid, prev, next, paint);
        prev = next;
    }
}

/// Evaluates and emits a smooth circular or elliptic arc with round-join capsule segments.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `(f32, f32, f32, f32)` - Ellipse center and radii `(cx, cy, rx, ry)` in `24x24` grid units.
/// - `(f32, f32)` - Start and end sweep angles `(start_rad, end_rad)` in radians.
/// - `usize` - Number of angular subdivisions.
/// - `(Color, f32)` - Stroke color and width in logical pixels.
fn icon_arc(
    dl: &mut DisplayList,
    grid: (f32, f32, f32),
    ellipse: (f32, f32, f32, f32),
    angles: (f32, f32),
    steps: usize,
    paint: (Color, f32),
) {
    let count: usize = steps.max(3);
    let mut prev: (f32, f32) = (
        ellipse.0 + ellipse.2 * angles.0.cos(),
        ellipse.1 + ellipse.3 * angles.0.sin(),
    );
    for step in 1..=count {
        let ratio: f32 = (step as f32) / (count as f32);
        let angle: f32 = angles.0 + (angles.1 - angles.0) * ratio;
        let next: (f32, f32) = (
            ellipse.0 + ellipse.2 * angle.cos(),
            ellipse.1 + ellipse.3 * angle.sin(),
        );
        icon_seg(dl, grid, prev, next, paint);
        prev = next;
    }
}

/// Emits a smooth anti-aliased filled SDF circle in the `24x24` optical grid.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `(f32, f32)` - Circle center `(cx, cy)` in `24x24` grid units.
/// - `f32` - Circle radius in `24x24` grid units.
/// - `Color` - Circle fill color.
fn icon_circle_fill(
    dl: &mut DisplayList,
    grid: (f32, f32, f32),
    center: (f32, f32),
    radius: f32,
    color: Color,
) {
    dl.push(DrawCommand::Circle {
        center: icon_pt(grid, center.0, center.1),
        radius: (radius * grid.2).max(0.75),
        color,
    });
}

/// Emits an anti-aliased SDF circular ring with optional duotone fill and crisp border stroke.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `(f32, f32)` - Ring center `(cx, cy)` in `24x24` grid units.
/// - `f32` - Ring radius in `24x24` grid units.
/// - `Color` - Optional interior fill color (`COLOR_TRANSPARENT` for hollow ring).
/// - `(Color, f32)` - Border stroke color and width in logical pixels.
fn icon_ring(
    dl: &mut DisplayList,
    grid: (f32, f32, f32),
    center: (f32, f32),
    radius: f32,
    fill: Color,
    paint: (Color, f32),
) {
    let diam: f32 = radius * 2.0;
    dl.push(DrawCommand::FillRoundedRect {
        rect: icon_rect(grid, (center.0 - radius, center.1 - radius, diam, diam)),
        color: fill,
        radius: CornerRadius::all((radius * grid.2).max(1.0)),
        border: Border::new(paint.1, paint.0),
    });
}

/// Emits a uniformly rounded SDF rectangle with optional duotone fill and optional border stroke.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `(f32, f32, f32, f32)` - Rectangle `(x, y, width, height)` in `24x24` grid units.
/// - `f32` - Uniform corner radius in `24x24` grid units.
/// - `Color` - Fill color.
/// - `(Color, f32)` - Border stroke color and width (`0.0` disables border).
fn icon_rrect(
    dl: &mut DisplayList,
    grid: (f32, f32, f32),
    box_xywh: (f32, f32, f32, f32),
    radius: f32,
    fill: Color,
    paint: (Color, f32),
) {
    let border: Border = if paint.1 > 0.0 {
        Border::new(paint.1, paint.0)
    } else {
        Border::default()
    };
    dl.push(DrawCommand::FillRoundedRect {
        rect: icon_rect(grid, box_xywh),
        color: fill,
        radius: CornerRadius::all((radius * grid.2).max(0.6)),
        border,
    });
}

/// Emits an asymmetrically rounded SDF rectangle with explicit per-corner radii.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `(f32, f32, f32, f32)` - Rectangle `(x, y, width, height)` in `24x24` grid units.
/// - `(f32, f32, f32, f32)` - Corner radii `(top_left, top_right, bottom_right, bottom_left)` in grid units.
/// - `Color` - Fill color.
/// - `(Color, f32)` - Border stroke color and width (`0.0` disables border).
fn icon_rrect_corners(
    dl: &mut DisplayList,
    grid: (f32, f32, f32),
    box_xywh: (f32, f32, f32, f32),
    radii: (f32, f32, f32, f32),
    fill: Color,
    paint: (Color, f32),
) {
    let border: Border = if paint.1 > 0.0 {
        Border::new(paint.1, paint.0)
    } else {
        Border::default()
    };
    dl.push(DrawCommand::FillRoundedRect {
        rect: icon_rect(grid, box_xywh),
        color: fill,
        radius: CornerRadius::new(
            radii.0 * grid.2,
            radii.1 * grid.2,
            radii.2 * grid.2,
            radii.3 * grid.2,
        ),
        border,
    });
}

/// Emits an anti-aliased filled triangle in the `24x24` optical grid.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform `(origin_x, origin_y, unit_scale)`.
/// - `[(f32, f32); 3]` - Triangle vertices `[p0, p1, p2]` in `24x24` grid units.
/// - `Color` - Triangle fill color.
fn icon_tri_fill(dl: &mut DisplayList, grid: (f32, f32, f32), pts: [(f32, f32); 3], color: Color) {
    dl.push(DrawCommand::Triangle {
        p0: icon_pt(grid, pts[0].0, pts[0].1),
        p1: icon_pt(grid, pts[1].0, pts[1].1),
        p2: icon_pt(grid, pts[2].0, pts[2].1),
        color,
    });
}

/// Draws the refined `Sidebar` icon with tinted navigation rail, crisp divider, and miniature nav bars.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_sidebar(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let rail_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let detail_paint: (Color, f32) = (
        color.multiply_alpha(ICON_DETAIL_ALPHA),
        (sw * ICON_DETAIL_STROKE_RATIO).max(1.0),
    );
    icon_rrect_corners(
        dl,
        grid,
        (3.2, 4.4, 6.0, 15.2),
        (2.4, 0.0, 0.0, 2.4),
        rail_tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_rrect(
        dl,
        grid,
        (2.75, 4.0, 18.5, 16.0),
        3.0,
        COLOR_TRANSPARENT,
        (color, sw),
    );
    icon_seg(dl, grid, (9.2, 4.5), (9.2, 19.5), (color, sw));
    icon_seg(dl, grid, (4.9, 8.2), (7.3, 8.2), detail_paint);
    icon_seg(dl, grid, (4.9, 11.4), (6.8, 11.4), detail_paint);
    icon_seg(dl, grid, (4.9, 14.6), (7.1, 14.6), detail_paint);
}

/// Draws the graceful rounded `Files` folder icon with curved tab shoulder and duotone interior tint.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_files(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_rrect_corners(
        dl,
        grid,
        (3.2, 7.6, 17.6, 11.6),
        (0.6, 2.2, 2.4, 2.4),
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_rrect_corners(
        dl,
        grid,
        (3.2, 4.8, 6.8, 3.2),
        (2.0, 2.0, 0.0, 0.0),
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_quad(dl, grid, [(2.8, 6.9), (2.8, 4.5), (5.2, 4.5)], 6, paint);
    icon_seg(dl, grid, (5.2, 4.5), (8.2, 4.5), paint);
    icon_cubic(
        dl,
        grid,
        [(8.2, 4.5), (9.9, 4.5), (10.3, 7.4), (12.0, 7.4)],
        10,
        paint,
    );
    icon_seg(dl, grid, (12.0, 7.4), (18.8, 7.4), paint);
    icon_quad(dl, grid, [(18.8, 7.4), (21.2, 7.4), (21.2, 9.8)], 6, paint);
    icon_seg(dl, grid, (21.2, 9.8), (21.2, 17.1), paint);
    icon_quad(
        dl,
        grid,
        [(21.2, 17.1), (21.2, 19.5), (18.8, 19.5)],
        6,
        paint,
    );
    icon_seg(dl, grid, (18.8, 19.5), (5.2, 19.5), paint);
    icon_quad(dl, grid, [(5.2, 19.5), (2.8, 19.5), (2.8, 17.1)], 6, paint);
    icon_seg(dl, grid, (2.8, 17.1), (2.8, 6.9), paint);
}

/// Draws the refined `Cpu` microchip icon with subtle inner core tint, neural center spark, and symmetric edge pins.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_cpu(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let core_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let detail_paint: (Color, f32) = (
        color.multiply_alpha(ICON_DETAIL_ALPHA),
        (sw * ICON_DETAIL_STROKE_RATIO).max(1.0),
    );
    icon_rrect(dl, grid, (6.2, 6.2, 11.6, 11.6), 2.5, tint, paint);
    icon_rrect(dl, grid, (9.1, 9.1, 5.8, 5.8), 1.3, core_tint, detail_paint);
    icon_circle_fill(dl, grid, (12.0, 12.0), 1.15, color);
    icon_seg(dl, grid, (9.3, 3.0), (9.3, 5.8), paint);
    icon_seg(dl, grid, (14.7, 3.0), (14.7, 5.8), paint);
    icon_seg(dl, grid, (9.3, 18.2), (9.3, 21.0), paint);
    icon_seg(dl, grid, (14.7, 18.2), (14.7, 21.0), paint);
    icon_seg(dl, grid, (3.0, 9.3), (5.8, 9.3), paint);
    icon_seg(dl, grid, (3.0, 14.7), (5.8, 14.7), paint);
    icon_seg(dl, grid, (18.2, 9.3), (21.0, 9.3), paint);
    icon_seg(dl, grid, (18.2, 14.7), (21.0, 14.7), paint);
}

/// Evaluates the smooth scalloped radius of the 8-tooth Settings gear at polar angle `theta`.
///
/// # Arguments
///
/// - `f32` - Polar angle in radians.
///
/// # Returns
///
/// - `f32` - Scalloped gear contour radius in `24x24` grid units.
#[must_use]
fn gear_contour_radius(theta: f32) -> f32 {
    let raw_wave: f32 =
        ((theta * ICON_GEAR_TEETH).cos() * ICON_GEAR_TOOTH_SHARPNESS).clamp(-1.0, 1.0);
    let norm: f32 = 0.5 + 0.5 * raw_wave;
    let smooth: f32 = norm * norm * (3.0 - 2.0 * norm);
    ICON_GEAR_ROOT_RADIUS + (ICON_GEAR_TIP_RADIUS - ICON_GEAR_ROOT_RADIUS) * smooth
}

/// Draws the precision 8-tooth scalloped `Gear` contour icon with subtle body tint and circular center bearing ring.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_gear(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_circle_fill(dl, grid, (12.0, 12.0), 7.1, tint);
    let r0: f32 = gear_contour_radius(0.0);
    let mut prev: (f32, f32) = (12.0 + r0, 12.0);
    for step in 1..=ICON_GEAR_SAMPLES {
        let theta: f32 = ICON_TAU * (step as f32) / (ICON_GEAR_SAMPLES as f32);
        let radius: f32 = gear_contour_radius(theta);
        let next: (f32, f32) = (12.0 + radius * theta.cos(), 12.0 + radius * theta.sin());
        icon_seg(dl, grid, prev, next, paint);
        prev = next;
    }
    icon_ring(dl, grid, (12.0, 12.0), 3.1, COLOR_TRANSPARENT, paint);
}

/// Draws the balanced rounded-cap `Plus` cross icon.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_plus(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    icon_seg(dl, grid, (12.0, 4.5), (12.0, 19.5), paint);
    icon_seg(dl, grid, (4.5, 12.0), (19.5, 12.0), paint);
}

/// Draws the smooth curved `Chat` speech bubble with gentle cubic-Bezier tail, duotone tint, and message lines.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_chat(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let detail_paint: (Color, f32) = (
        color.multiply_alpha(ICON_DETAIL_ALPHA),
        (sw * ICON_DETAIL_STROKE_RATIO).max(1.0),
    );
    icon_rrect_corners(
        dl,
        grid,
        (3.4, 4.1, 17.2, 12.4),
        (3.8, 3.8, 3.8, 1.0),
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_seg(dl, grid, (7.0, 3.8), (17.0, 3.8), paint);
    icon_cubic(
        dl,
        grid,
        [(17.0, 3.8), (19.7, 3.8), (21.0, 5.1), (21.0, 7.8)],
        8,
        paint,
    );
    icon_seg(dl, grid, (21.0, 7.8), (21.0, 12.8), paint);
    icon_cubic(
        dl,
        grid,
        [(21.0, 12.8), (21.0, 15.5), (19.7, 16.8), (17.0, 16.8)],
        8,
        paint,
    );
    icon_seg(dl, grid, (17.0, 16.8), (8.6, 16.8), paint);
    icon_cubic(
        dl,
        grid,
        [(8.6, 16.8), (6.8, 18.2), (5.2, 19.6), (3.6, 20.1)],
        10,
        paint,
    );
    icon_cubic(
        dl,
        grid,
        [(3.6, 20.1), (3.8, 18.0), (3.0, 16.1), (3.0, 13.8)],
        10,
        paint,
    );
    icon_seg(dl, grid, (3.0, 13.8), (3.0, 7.8), paint);
    icon_cubic(
        dl,
        grid,
        [(3.0, 7.8), (3.0, 5.1), (4.3, 3.8), (7.0, 3.8)],
        8,
        paint,
    );
    icon_seg(dl, grid, (7.5, 8.8), (16.5, 8.8), detail_paint);
    icon_seg(dl, grid, (7.5, 12.2), (13.4, 12.2), detail_paint);
}

/// Draws the crisp `Clock` icon with subtle cardinal optical ticks, smooth hands, and center pivot dot.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_clock(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let detail_paint: (Color, f32) = (
        color.multiply_alpha(ICON_DETAIL_ALPHA),
        (sw * ICON_DETAIL_STROKE_RATIO).max(1.0),
    );
    icon_ring(dl, grid, (12.0, 12.0), 9.0, tint, paint);
    icon_seg(dl, grid, (12.0, 4.9), (12.0, 5.7), detail_paint);
    icon_seg(dl, grid, (18.3, 12.0), (19.1, 12.0), detail_paint);
    icon_seg(dl, grid, (12.0, 18.3), (12.0, 19.1), detail_paint);
    icon_seg(dl, grid, (4.9, 12.0), (5.7, 12.0), detail_paint);
    icon_seg(dl, grid, (12.0, 12.0), (12.0, 7.4), paint);
    icon_seg(dl, grid, (12.0, 12.0), (15.5, 14.0), paint);
    icon_circle_fill(dl, grid, (12.0, 12.0), 1.05, color);
}

/// Draws the refined stacked elliptic `Memory` semantic database ring icon with duotone cap tint.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_memory(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let cap_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_rrect(
        dl,
        grid,
        (4.5, 6.2, 15.0, 11.6),
        3.2,
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_rrect(
        dl,
        grid,
        (4.7, 4.0, 14.6, 5.0),
        2.5,
        cap_tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_arc(dl, grid, (12.0, 6.5, 7.5, 2.8), (0.0, ICON_TAU), 28, paint);
    icon_seg(dl, grid, (4.5, 6.5), (4.5, 17.5), paint);
    icon_seg(dl, grid, (19.5, 6.5), (19.5, 17.5), paint);
    icon_arc(dl, grid, (12.0, 12.0, 7.5, 2.8), (0.0, ICON_PI), 16, paint);
    icon_arc(dl, grid, (12.0, 17.5, 7.5, 2.8), (0.0, ICON_PI), 16, paint);
}

/// Draws the optical `Search` magnifying glass icon with tinted lens, specular glint arc, and rounded 45-degree handle.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_search(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let detail_paint: (Color, f32) = (
        color.multiply_alpha(ICON_DETAIL_ALPHA),
        (sw * ICON_DETAIL_STROKE_RATIO).max(1.0),
    );
    icon_ring(dl, grid, (10.5, 10.5), 6.8, tint, paint);
    icon_arc(
        dl,
        grid,
        (10.5, 10.5, 4.3, 4.3),
        (-2.55, -1.72),
        8,
        detail_paint,
    );
    icon_seg(dl, grid, (15.5, 15.5), (20.4, 20.4), (color, sw * 1.12));
}

/// Draws the `Replay` icon featuring a 300-degree counter-clockwise arc, crisp arrowhead, and centered play triangle.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_replay(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let tri_stroke: (Color, f32) = (color, (sw * 0.72).max(1.0));
    icon_circle_fill(dl, grid, (12.0, 12.0), 8.2, tint);
    icon_arc(
        dl,
        grid,
        (12.0, 12.0, 8.4, 8.4),
        (-0.75 * ICON_PI, 2.88),
        32,
        paint,
    );
    icon_polyline(
        dl,
        grid,
        &[(6.4, 2.8), (6.06, 6.06), (9.4, 5.75)],
        false,
        paint,
    );
    let tri_pts: [(f32, f32); 3] = [(10.1, 8.9), (15.4, 12.0), (10.1, 15.1)];
    icon_tri_fill(dl, grid, tri_pts, color);
    icon_polyline(dl, grid, &tri_pts, true, tri_stroke);
}

/// Draws the `Analytics` icon with crisp baseline, three rounded ascending duotone bars, and smooth Bezier sparkline.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_analytics(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let bar_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let bar_stroke: (Color, f32) = (color, (sw * ICON_DETAIL_STROKE_RATIO).max(1.0));
    icon_seg(dl, grid, (3.0, 20.0), (21.0, 20.0), paint);
    icon_rrect_corners(
        dl,
        grid,
        (4.3, 14.5, 3.4, 5.1),
        (1.0, 1.0, 0.3, 0.3),
        bar_tint,
        bar_stroke,
    );
    icon_rrect_corners(
        dl,
        grid,
        (10.3, 11.4, 3.4, 8.2),
        (1.0, 1.0, 0.3, 0.3),
        bar_tint,
        bar_stroke,
    );
    icon_rrect_corners(
        dl,
        grid,
        (16.3, 8.2, 3.4, 11.4),
        (1.0, 1.0, 0.3, 0.3),
        bar_tint,
        bar_stroke,
    );
    icon_cubic(
        dl,
        grid,
        [(4.4, 10.6), (9.2, 10.0), (13.4, 6.8), (19.6, 4.0)],
        14,
        paint,
    );
    icon_circle_fill(dl, grid, (19.6, 4.0), 1.25, color);
}

/// Draws the `Voice` microphone icon with duotone capsule, curved U-shaped cradle arc, and rounded stand base.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_voice(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let cap_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let detail_paint: (Color, f32) = (
        color.multiply_alpha(ICON_DETAIL_ALPHA),
        (sw * ICON_DETAIL_STROKE_RATIO).max(1.0),
    );
    icon_rrect(dl, grid, (8.8, 3.0, 6.4, 10.4), 3.2, cap_tint, paint);
    icon_seg(dl, grid, (10.6, 7.6), (13.4, 7.6), detail_paint);
    icon_seg(dl, grid, (5.6, 10.4), (5.6, 11.0), paint);
    icon_arc(dl, grid, (12.0, 11.0, 6.4, 6.0), (0.0, ICON_PI), 18, paint);
    icon_seg(dl, grid, (18.4, 10.4), (18.4, 11.0), paint);
    icon_seg(dl, grid, (12.0, 17.0), (12.0, 20.6), paint);
    icon_seg(dl, grid, (8.4, 20.6), (15.6, 20.6), paint);
}

/// Draws the muted `MicOff` microphone icon with a crisp diagonal mute slash.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_mic_off(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let muted_color: Color = color.multiply_alpha(ICON_MUTED_GLYPH_ALPHA);
    draw_icon_voice(dl, grid, muted_color, sw);
    icon_seg(dl, grid, (3.6, 3.6), (20.4, 20.4), (color, sw * 1.05));
}

/// Draws the `Volume` speaker icon with smooth rounded cone silhouette and two concentric sound-wave arcs.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_volume(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let outer_wave: (Color, f32) = (color.multiply_alpha(ICON_DETAIL_ALPHA), sw);
    icon_rrect(
        dl,
        grid,
        (3.4, 9.2, 4.0, 5.6),
        1.0,
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_tri_fill(dl, grid, [(6.6, 12.0), (11.6, 5.8), (11.6, 18.2)], tint);
    icon_quad(dl, grid, [(3.2, 10.1), (3.2, 9.0), (4.3, 9.0)], 5, paint);
    icon_seg(dl, grid, (4.3, 9.0), (6.8, 9.0), paint);
    icon_seg(dl, grid, (6.8, 9.0), (10.7, 5.6), paint);
    icon_quad(dl, grid, [(10.7, 5.6), (11.8, 4.8), (11.8, 6.3)], 5, paint);
    icon_seg(dl, grid, (11.8, 6.3), (11.8, 17.7), paint);
    icon_quad(
        dl,
        grid,
        [(11.8, 17.7), (11.8, 19.2), (10.7, 18.4)],
        5,
        paint,
    );
    icon_seg(dl, grid, (10.7, 18.4), (6.8, 15.0), paint);
    icon_seg(dl, grid, (6.8, 15.0), (4.3, 15.0), paint);
    icon_quad(dl, grid, [(4.3, 15.0), (3.2, 15.0), (3.2, 13.9)], 5, paint);
    icon_seg(dl, grid, (3.2, 13.9), (3.2, 10.1), paint);
    icon_arc(dl, grid, (12.4, 12.0, 3.8, 4.4), (-0.78, 0.78), 10, paint);
    icon_arc(
        dl,
        grid,
        (12.4, 12.0, 7.2, 8.2),
        (-0.76, 0.76),
        14,
        outer_wave,
    );
}

/// Draws the `Terminal` console icon with tinted rounded window frame, prompt chevron, and underscore cursor.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_terminal(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_rrect(dl, grid, (2.75, 4.0, 18.5, 16.0), 3.0, tint, paint);
    icon_polyline(
        dl,
        grid,
        &[(6.6, 8.9), (10.4, 12.1), (6.6, 15.3)],
        false,
        paint,
    );
    icon_seg(dl, grid, (12.2, 15.3), (17.2, 15.3), paint);
}

/// Draws the constellation `Swarm` hub-and-spoke network icon with three ringed nodes, curved arcs, and central core.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_swarm(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let node_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let link_w: f32 = (sw * ICON_DETAIL_STROKE_RATIO).max(1.0);
    let arc_paint: (Color, f32) = (color.multiply_alpha(ICON_DETAIL_ALPHA), link_w);
    let spoke_paint: (Color, f32) = (color, link_w);
    icon_quad(
        dl,
        grid,
        [(10.3, 7.1), (7.6, 10.4), (6.6, 14.8)],
        10,
        arc_paint,
    );
    icon_quad(
        dl,
        grid,
        [(13.7, 7.1), (16.4, 10.4), (17.4, 14.8)],
        10,
        arc_paint,
    );
    icon_quad(
        dl,
        grid,
        [(8.0, 17.8), (12.0, 19.2), (16.0, 17.8)],
        10,
        arc_paint,
    );
    icon_seg(dl, grid, (12.0, 7.7), (12.0, 11.4), spoke_paint);
    icon_seg(dl, grid, (7.7, 15.9), (10.7, 13.7), spoke_paint);
    icon_seg(dl, grid, (16.3, 15.9), (13.3, 13.7), spoke_paint);
    icon_circle_fill(dl, grid, (12.0, 12.8), 2.3, node_tint);
    icon_circle_fill(dl, grid, (12.0, 12.8), 1.35, color);
    icon_ring(dl, grid, (12.0, 5.2), 2.45, node_tint, paint);
    icon_ring(dl, grid, (5.6, 17.2), 2.45, node_tint, paint);
    icon_ring(dl, grid, (18.4, 17.2), 2.45, node_tint, paint);
}

/// Draws the sleek open-book `Rules` icon with curved spine arches, page tints, and balanced typography lines.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_rules(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let detail_w: f32 = (sw * ICON_DETAIL_STROKE_RATIO).max(1.0);
    let detail_paint: (Color, f32) = (color.multiply_alpha(ICON_DETAIL_ALPHA), detail_w);
    icon_rrect_corners(
        dl,
        grid,
        (3.3, 5.2, 8.5, 13.4),
        (1.6, 2.2, 1.2, 1.2),
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_rrect_corners(
        dl,
        grid,
        (12.2, 5.2, 8.5, 13.4),
        (2.2, 1.6, 1.2, 1.2),
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_quad(dl, grid, [(3.0, 6.2), (3.0, 4.8), (4.6, 4.8)], 5, paint);
    icon_seg(dl, grid, (4.6, 4.8), (8.4, 4.8), paint);
    icon_cubic(
        dl,
        grid,
        [(8.4, 4.8), (10.6, 4.8), (12.0, 6.0), (12.0, 7.8)],
        8,
        paint,
    );
    icon_cubic(
        dl,
        grid,
        [(12.0, 7.8), (12.0, 6.0), (13.4, 4.8), (15.6, 4.8)],
        8,
        paint,
    );
    icon_seg(dl, grid, (15.6, 4.8), (19.4, 4.8), paint);
    icon_quad(dl, grid, [(19.4, 4.8), (21.0, 4.8), (21.0, 6.2)], 5, paint);
    icon_seg(dl, grid, (21.0, 6.2), (21.0, 17.4), paint);
    icon_quad(
        dl,
        grid,
        [(21.0, 17.4), (21.0, 18.6), (19.6, 18.6)],
        5,
        paint,
    );
    icon_seg(dl, grid, (19.6, 18.6), (15.4, 18.6), paint);
    icon_cubic(
        dl,
        grid,
        [(15.4, 18.6), (13.2, 18.6), (12.0, 19.4), (12.0, 20.1)],
        8,
        paint,
    );
    icon_cubic(
        dl,
        grid,
        [(12.0, 20.1), (12.0, 19.4), (10.8, 18.6), (8.6, 18.6)],
        8,
        paint,
    );
    icon_seg(dl, grid, (8.6, 18.6), (4.4, 18.6), paint);
    icon_quad(dl, grid, [(4.4, 18.6), (3.0, 18.6), (3.0, 17.4)], 5, paint);
    icon_seg(dl, grid, (3.0, 17.4), (3.0, 6.2), paint);
    icon_seg(dl, grid, (12.0, 7.8), (12.0, 19.9), (color, detail_w));
    icon_seg(dl, grid, (5.6, 9.2), (9.4, 9.2), detail_paint);
    icon_seg(dl, grid, (5.6, 12.2), (9.0, 12.2), detail_paint);
    icon_seg(dl, grid, (5.6, 15.2), (8.4, 15.2), detail_paint);
    icon_seg(dl, grid, (14.6, 9.2), (18.4, 9.2), detail_paint);
    icon_seg(dl, grid, (14.6, 12.2), (18.4, 12.2), detail_paint);
    icon_seg(dl, grid, (14.6, 15.2), (17.2, 15.2), detail_paint);
}

/// Draws the modular `Plugins` extensions grid icon with an elevated detached accent block.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_plugins(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let accent_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_rrect(dl, grid, (3.4, 4.4, 7.2, 7.2), 1.8, tint, paint);
    icon_rrect(dl, grid, (3.4, 13.0, 7.2, 7.2), 1.8, tint, paint);
    icon_rrect(dl, grid, (12.0, 13.0, 7.2, 7.2), 1.8, tint, paint);
    icon_rrect(dl, grid, (13.6, 3.0, 7.2, 7.2), 2.0, accent_tint, paint);
    icon_circle_fill(dl, grid, (17.2, 6.6), 1.0, color);
}

/// Draws the continuous macOS Command looped-square `Palette` glyph with four tangent corner loops.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_palette(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let half_pi: f32 = ICON_PI * 0.5;
    icon_rrect(
        dl,
        grid,
        (9.0, 9.0, 6.0, 6.0),
        0.8,
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_arc(
        dl,
        grid,
        (6.15, 6.15, 2.85, 2.85),
        (half_pi, ICON_TAU),
        18,
        paint,
    );
    icon_arc(
        dl,
        grid,
        (17.85, 6.15, 2.85, 2.85),
        (-ICON_PI, half_pi),
        18,
        paint,
    );
    icon_arc(
        dl,
        grid,
        (17.85, 17.85, 2.85, 2.85),
        (-half_pi, ICON_PI),
        18,
        paint,
    );
    icon_arc(
        dl,
        grid,
        (6.15, 17.85, 2.85, 2.85),
        (0.0, ICON_PI * 1.5),
        18,
        paint,
    );
    icon_seg(dl, grid, (9.0, 6.15), (9.0, 17.85), paint);
    icon_seg(dl, grid, (15.0, 6.15), (15.0, 17.85), paint);
    icon_seg(dl, grid, (6.15, 9.0), (17.85, 9.0), paint);
    icon_seg(dl, grid, (6.15, 15.0), (17.85, 15.0), paint);
}

/// Draws the rounded `Lock` padlock icon with duotone body, U-shaped shackle arch, and keyhole pin.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_lock(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let body_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let pin_w: f32 = (sw * ICON_DETAIL_STROKE_RATIO).max(1.0);
    icon_rrect(dl, grid, (4.4, 10.6, 15.2, 9.8), 2.6, body_tint, paint);
    icon_seg(dl, grid, (7.6, 10.6), (7.6, 7.6), paint);
    icon_arc(
        dl,
        grid,
        (12.0, 7.6, 4.4, 4.4),
        (ICON_PI, ICON_TAU),
        18,
        paint,
    );
    icon_seg(dl, grid, (16.4, 7.6), (16.4, 10.6), paint);
    icon_circle_fill(dl, grid, (12.0, 14.5), 1.35, color);
    icon_seg(dl, grid, (12.0, 15.3), (12.0, 17.3), (color, pin_w));
}

/// Draws the concave four-point Bezier `Sparkles` star with a companion twinkle star and dot accent.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_sparkles(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let star_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let detail_w: f32 = (sw * ICON_DETAIL_STROKE_RATIO).max(1.0);
    let twinkle_paint: (Color, f32) = (color, detail_w);
    icon_tri_fill(
        dl,
        grid,
        [(10.2, 4.7), (11.9, 10.5), (8.5, 10.5)],
        star_tint,
    );
    icon_tri_fill(
        dl,
        grid,
        [(17.7, 12.2), (11.9, 13.9), (11.9, 10.5)],
        star_tint,
    );
    icon_tri_fill(
        dl,
        grid,
        [(10.2, 19.7), (8.5, 13.9), (11.9, 13.9)],
        star_tint,
    );
    icon_tri_fill(dl, grid, [(2.7, 12.2), (8.5, 10.5), (8.5, 13.9)], star_tint);
    icon_cubic(
        dl,
        grid,
        [(10.2, 4.4), (10.6, 9.4), (13.0, 11.8), (18.0, 12.2)],
        10,
        paint,
    );
    icon_cubic(
        dl,
        grid,
        [(18.0, 12.2), (13.0, 12.6), (10.6, 15.0), (10.2, 20.0)],
        10,
        paint,
    );
    icon_cubic(
        dl,
        grid,
        [(10.2, 20.0), (9.8, 15.0), (7.4, 12.6), (2.4, 12.2)],
        10,
        paint,
    );
    icon_cubic(
        dl,
        grid,
        [(2.4, 12.2), (7.4, 11.8), (9.8, 9.4), (10.2, 4.4)],
        10,
        paint,
    );
    icon_quad(
        dl,
        grid,
        [(18.5, 2.8), (18.5, 5.5), (21.2, 5.5)],
        6,
        twinkle_paint,
    );
    icon_quad(
        dl,
        grid,
        [(21.2, 5.5), (18.5, 5.5), (18.5, 8.2)],
        6,
        twinkle_paint,
    );
    icon_quad(
        dl,
        grid,
        [(18.5, 8.2), (18.5, 5.5), (15.8, 5.5)],
        6,
        twinkle_paint,
    );
    icon_quad(
        dl,
        grid,
        [(15.8, 5.5), (18.5, 5.5), (18.5, 2.8)],
        6,
        twinkle_paint,
    );
    icon_circle_fill(
        dl,
        grid,
        (18.4, 18.4),
        1.0,
        color.multiply_alpha(ICON_DETAIL_ALPHA),
    );
}

/// Draws the refined solar `Sun` icon with tinted center disc and eight symmetric rounded rays.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_sun(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let core_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_ring(dl, grid, (12.0, 12.0), 4.3, core_tint, paint);
    for idx in 0..8usize {
        let angle: f32 = ICON_TAU * (idx as f32) / 8.0;
        let cos_a: f32 = angle.cos();
        let sin_a: f32 = angle.sin();
        icon_seg(
            dl,
            grid,
            (12.0 + 7.2 * cos_a, 12.0 + 7.2 * sin_a),
            (12.0 + 9.3 * cos_a, 12.0 + 9.3 * sin_a),
            paint,
        );
    }
}

/// Draws the smooth crescent `Moon` icon with outer circular sweep, concave Bezier scoop, and companion star.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_moon(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    let detail_paint: (Color, f32) = (
        color.multiply_alpha(ICON_DETAIL_ALPHA),
        (sw * ICON_DETAIL_STROKE_RATIO).max(1.0),
    );
    let start_rad: f32 = 0.52;
    let end_rad: f32 = 4.90;
    let tip_bottom: (f32, f32) = (12.0 + 8.4 * start_rad.cos(), 12.0 + 8.4 * start_rad.sin());
    let tip_top: (f32, f32) = (12.0 + 8.4 * end_rad.cos(), 12.0 + 8.4 * end_rad.sin());
    icon_arc(
        dl,
        grid,
        (12.0, 12.0, 8.4, 8.4),
        (start_rad, end_rad),
        26,
        paint,
    );
    icon_cubic(
        dl,
        grid,
        [tip_top, (9.8, 8.2), (12.2, 15.8), tip_bottom],
        18,
        paint,
    );
    icon_seg(dl, grid, (18.4, 4.6), (18.4, 7.6), detail_paint);
    icon_seg(dl, grid, (16.9, 6.1), (19.9, 6.1), detail_paint);
}

/// Draws the point-symmetric dual-arc `Refresh` sync icon with crisp rounded arrowheads.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_refresh(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    icon_arc(dl, grid, (12.0, 12.0, 8.0, 8.0), (-2.88, -0.44), 18, paint);
    icon_polyline(
        dl,
        grid,
        &[(19.4, 5.2), (19.24, 8.6), (16.0, 8.4)],
        false,
        paint,
    );
    icon_arc(dl, grid, (12.0, 12.0, 8.0, 8.0), (0.26, 2.7), 18, paint);
    icon_polyline(
        dl,
        grid,
        &[(4.6, 18.8), (4.76, 15.4), (8.0, 15.6)],
        false,
        paint,
    );
}

/// Draws the optically balanced rounded-cap `Close` cross icon.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_close(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    icon_seg(dl, grid, (5.8, 5.8), (18.2, 18.2), paint);
    icon_seg(dl, grid, (18.2, 5.8), (5.8, 18.2), paint);
}

/// Draws the refined three-bar drawer `Menu` icon with subtle middle-bar optical rhythm.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_menu(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    icon_seg(dl, grid, (4.0, 6.6), (20.0, 6.6), paint);
    icon_seg(dl, grid, (4.0, 12.0), (17.2, 12.0), paint);
    icon_seg(dl, grid, (4.0, 17.4), (20.0, 17.4), paint);
}

/// Draws the tapered rounded `Trash` bin icon with duotone body, lid handle arch, and interior flutes.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_trash(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let detail_paint: (Color, f32) = (
        color.multiply_alpha(ICON_DETAIL_ALPHA),
        (sw * ICON_DETAIL_STROKE_RATIO).max(1.0),
    );
    icon_rrect_corners(
        dl,
        grid,
        (6.2, 7.6, 11.6, 12.2),
        (0.4, 0.4, 2.2, 2.2),
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_seg(dl, grid, (3.8, 6.8), (20.2, 6.8), paint);
    icon_seg(dl, grid, (9.0, 6.8), (9.0, 4.9), paint);
    icon_quad(dl, grid, [(9.0, 4.9), (9.0, 3.6), (10.4, 3.6)], 5, paint);
    icon_seg(dl, grid, (10.4, 3.6), (13.6, 3.6), paint);
    icon_quad(dl, grid, [(13.6, 3.6), (15.0, 3.6), (15.0, 4.9)], 5, paint);
    icon_seg(dl, grid, (15.0, 4.9), (15.0, 6.8), paint);
    icon_seg(dl, grid, (5.6, 6.8), (6.5, 18.2), paint);
    icon_quad(dl, grid, [(6.5, 18.2), (6.7, 20.2), (8.7, 20.2)], 5, paint);
    icon_seg(dl, grid, (8.7, 20.2), (15.3, 20.2), paint);
    icon_quad(
        dl,
        grid,
        [(15.3, 20.2), (17.3, 20.2), (17.5, 18.2)],
        5,
        paint,
    );
    icon_seg(dl, grid, (17.5, 18.2), (18.4, 6.8), paint);
    icon_seg(dl, grid, (9.8, 10.6), (10.1, 16.8), detail_paint);
    icon_seg(dl, grid, (14.2, 10.6), (13.9, 16.8), detail_paint);
}

/// Draws the overlapping rounded-sheet `Copy` clipboard icon with duotone front page.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_copy(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let front_tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_seg(dl, grid, (15.2, 7.2), (15.2, 5.2), paint);
    icon_quad(dl, grid, [(15.2, 5.2), (15.2, 3.4), (13.4, 3.4)], 5, paint);
    icon_seg(dl, grid, (13.4, 3.4), (5.4, 3.4), paint);
    icon_quad(dl, grid, [(5.4, 3.4), (3.6, 3.4), (3.6, 5.2)], 5, paint);
    icon_seg(dl, grid, (3.6, 5.2), (3.6, 13.4), paint);
    icon_quad(dl, grid, [(3.6, 13.4), (3.6, 15.2), (5.4, 15.2)], 5, paint);
    icon_seg(dl, grid, (5.4, 15.2), (7.2, 15.2), paint);
    icon_rrect(dl, grid, (8.4, 8.4, 12.0, 12.0), 2.4, front_tint, paint);
}

/// Draws the optically centered right-pointing disclosure chevron icon.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_chevron_right(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    icon_polyline(
        dl,
        grid,
        &[(9.2, 5.8), (15.4, 12.0), (9.2, 18.2)],
        false,
        (color, sw),
    );
}

/// Draws the optically centered downward disclosure chevron icon.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_chevron_down(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    icon_polyline(
        dl,
        grid,
        &[(5.8, 9.2), (12.0, 15.4), (18.2, 9.2)],
        false,
        (color, sw),
    );
}

/// Draws a balanced rounded-cap confirmation checkmark icon.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_check(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    icon_polyline(
        dl,
        grid,
        &[(4.8, 12.6), (9.6, 17.4), (19.4, 6.8)],
        false,
        (color, sw),
    );
}

/// Draws a sleek paper-plane `Send` icon with subtle wing duotone fill.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_send(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ACCENT_ALPHA);
    let paint: (Color, f32) = (color, sw);
    let detail_paint: (Color, f32) = (
        color.multiply_alpha(ICON_DETAIL_ALPHA),
        (sw * ICON_DETAIL_STROKE_RATIO).max(1.0),
    );
    icon_tri_fill(dl, grid, [(3.6, 10.6), (20.4, 3.6), (13.4, 20.4)], tint);
    icon_polyline(
        dl,
        grid,
        &[(3.6, 10.6), (20.4, 3.6), (13.4, 20.4), (10.6, 13.4)],
        true,
        paint,
    );
    icon_seg(dl, grid, (10.6, 13.4), (20.4, 3.6), detail_paint);
}

/// Draws the classic curved `Phone` handset icon with smooth Bezier spine and subtle duotone accents.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_phone(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_circle_fill(dl, grid, (7.1, 6.9), 2.3, tint);
    icon_circle_fill(dl, grid, (17.1, 16.9), 2.3, tint);
    icon_seg(dl, grid, (5.4, 3.6), (8.4, 3.6), paint);
    icon_quad(dl, grid, [(8.4, 3.6), (9.8, 3.6), (10.2, 5.2)], 6, paint);
    icon_seg(dl, grid, (10.2, 5.2), (10.8, 7.6), paint);
    icon_quad(dl, grid, [(10.8, 7.6), (11.1, 8.8), (10.0, 9.6)], 6, paint);
    icon_seg(dl, grid, (10.0, 9.6), (8.6, 10.6), paint);
    icon_cubic(
        dl,
        grid,
        [(8.6, 10.6), (9.8, 12.6), (11.4, 14.2), (13.4, 15.4)],
        12,
        paint,
    );
    icon_seg(dl, grid, (13.4, 15.4), (14.4, 14.0), paint);
    icon_quad(
        dl,
        grid,
        [(14.4, 14.0), (15.2, 12.9), (16.4, 13.2)],
        6,
        paint,
    );
    icon_seg(dl, grid, (16.4, 13.2), (18.8, 13.8), paint);
    icon_quad(
        dl,
        grid,
        [(18.8, 13.8), (20.4, 14.2), (20.4, 15.6)],
        6,
        paint,
    );
    icon_seg(dl, grid, (20.4, 15.6), (20.4, 18.6), paint);
    icon_quad(
        dl,
        grid,
        [(20.4, 18.6), (20.4, 20.6), (18.2, 20.6)],
        6,
        paint,
    );
    icon_cubic(
        dl,
        grid,
        [(18.2, 20.6), (10.4, 20.4), (3.6, 13.6), (3.4, 5.8)],
        20,
        paint,
    );
    icon_quad(dl, grid, [(3.4, 5.8), (3.4, 3.6), (5.4, 3.6)], 6, paint);
}

/// Draws the `PhoneOff` hang-up handset icon with a crisp diagonal disconnect slash.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_phone_off(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let muted_color: Color = color.multiply_alpha(ICON_MUTED_GLYPH_ALPHA);
    draw_icon_phone(dl, grid, muted_color, sw);
    icon_seg(dl, grid, (3.4, 3.4), (20.6, 20.6), (color, sw * 1.05));
}

/// Draws the `Export` tray-and-upward-arrow vector icon representing privacy-redacted transcript export.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_export(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    icon_seg(dl, grid, (12.0, 15.0), (12.0, 4.2), paint);
    icon_seg(dl, grid, (8.2, 8.0), (12.0, 4.2), paint);
    icon_seg(dl, grid, (15.8, 8.0), (12.0, 4.2), paint);
    icon_seg(dl, grid, (4.5, 14.0), (4.5, 18.8), paint);
    icon_seg(dl, grid, (19.5, 14.0), (19.5, 18.8), paint);
    icon_seg(dl, grid, (4.5, 18.8), (19.5, 18.8), paint);
}

/// Draws the `Camera` vector icon with a rounded body, top viewfinder crown, and central lens ring.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_camera(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    let fill: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    dl.push(DrawCommand::FillRoundedRect {
        rect: icon_rect(grid, (2.6, 6.8, 18.8, 12.6)),
        color: fill,
        radius: CornerRadius::all((2.6 * grid.2).max(1.0)),
        border: Border::new(sw, color),
    });
    icon_polyline(
        dl,
        grid,
        &[(7.4, 6.8), (9.0, 4.4), (15.0, 4.4), (16.6, 6.8)],
        false,
        paint,
    );
    icon_ring(dl, grid, (12.0, 13.1), 3.3, COLOR_TRANSPARENT, paint);
    icon_circle_fill(
        dl,
        grid,
        (12.0, 13.1),
        1.0,
        color.multiply_alpha(ICON_DETAIL_ALPHA),
    );
}

/// Draws the `FlipCamera` vector icon with opposing curved swap arrows orbiting a central lens dot.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_flip_camera(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    icon_arc(
        dl,
        grid,
        (12.0, 12.0, 7.2, 7.2),
        (-ICON_PI * 0.85, -ICON_PI * 0.12),
        14,
        paint,
    );
    icon_seg(dl, grid, (18.7, 9.4), (19.6, 5.9), paint);
    icon_seg(dl, grid, (18.7, 9.4), (15.2, 8.9), paint);
    icon_arc(
        dl,
        grid,
        (12.0, 12.0, 7.2, 7.2),
        (ICON_PI * 0.15, ICON_PI * 0.88),
        14,
        paint,
    );
    icon_seg(dl, grid, (5.3, 14.6), (4.4, 18.1), paint);
    icon_seg(dl, grid, (5.3, 14.6), (8.8, 15.1), paint);
    icon_circle_fill(
        dl,
        grid,
        (12.0, 12.0),
        1.7,
        color.multiply_alpha(ICON_DETAIL_ALPHA),
    );
}

/// Draws the `ScreenShare` vector icon with a widescreen display frame, stand, and upward broadcast arrow.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector display list.
/// - `(f32, f32, f32)` - Optical grid transform.
/// - `Color` - Primary foreground color.
/// - `f32` - Primary stroke width in logical pixels.
fn draw_icon_screen_share(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    let fill: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    dl.push(DrawCommand::FillRoundedRect {
        rect: icon_rect(grid, (2.6, 3.8, 18.8, 12.6)),
        color: fill,
        radius: CornerRadius::all((2.2 * grid.2).max(1.0)),
        border: Border::new(sw, color),
    });
    icon_seg(dl, grid, (8.0, 20.0), (16.0, 20.0), paint);
    icon_seg(dl, grid, (12.0, 16.4), (12.0, 20.0), paint);
    icon_seg(dl, grid, (12.0, 13.4), (12.0, 7.0), paint);
    icon_seg(dl, grid, (9.2, 9.8), (12.0, 7.0), paint);
    icon_seg(dl, grid, (14.8, 9.8), (12.0, 7.0), paint);
}

/// Draws a speaker silhouette with a mute cross (`24x24` optical grid).
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination display list.
/// - `(f32, f32, f32)` - Normalized `(origin_x, origin_y, unit_scale)` grid transform.
/// - `Color` - Foreground stroke color.
/// - `f32` - Normalized primary stroke width in logical pixels.
fn draw_icon_volume_off(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let muted_col: Color = color.multiply_alpha(ICON_MUTED_GLYPH_ALPHA);
    let tint: Color = muted_col.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (muted_col, sw);
    let slash: (Color, f32) = (color, sw);
    icon_rrect(
        dl,
        grid,
        (3.4, 9.2, 4.0, 5.6),
        1.0,
        tint,
        (COLOR_TRANSPARENT, 0.0),
    );
    icon_tri_fill(dl, grid, [(6.6, 12.0), (11.6, 5.8), (11.6, 18.2)], tint);
    icon_quad(dl, grid, [(3.2, 10.1), (3.2, 9.0), (4.3, 9.0)], 5, paint);
    icon_seg(dl, grid, (4.3, 9.0), (6.8, 9.0), paint);
    icon_seg(dl, grid, (6.8, 9.0), (10.7, 5.6), paint);
    icon_quad(dl, grid, [(10.7, 5.6), (11.8, 4.8), (11.8, 6.3)], 5, paint);
    icon_seg(dl, grid, (11.8, 6.3), (11.8, 17.7), paint);
    icon_quad(
        dl,
        grid,
        [(11.8, 17.7), (11.8, 19.2), (10.7, 18.4)],
        5,
        paint,
    );
    icon_seg(dl, grid, (10.7, 18.4), (6.8, 15.0), paint);
    icon_seg(dl, grid, (6.8, 15.0), (4.3, 15.0), paint);
    icon_quad(dl, grid, [(4.3, 15.0), (3.2, 15.0), (3.2, 13.9)], 5, paint);
    icon_seg(dl, grid, (3.2, 13.9), (3.2, 10.1), paint);
    icon_seg(dl, grid, (15.5, 9.5), (20.5, 14.5), slash);
    icon_seg(dl, grid, (20.5, 9.5), (15.5, 14.5), slash);
}

/// Draws a phone earpiece receiver handset silhouette (`24x24` optical grid).
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination display list.
/// - `(f32, f32, f32)` - Normalized `(origin_x, origin_y, unit_scale)` grid transform.
/// - `Color` - Foreground stroke color.
/// - `f32` - Normalized primary stroke width in logical pixels.
fn draw_icon_earpiece(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_rrect(dl, grid, (7.2, 3.6, 9.6, 16.8), 2.6, tint, (color, sw));
    icon_seg(dl, grid, (10.2, 6.8), (13.8, 6.8), paint);
    icon_circle_fill(dl, grid, (12.0, 17.4), 0.95, color);
}

/// Draws an over-ear headphones silhouette (`24x24` optical grid).
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination display list.
/// - `(f32, f32, f32)` - Normalized `(origin_x, origin_y, unit_scale)` grid transform.
/// - `Color` - Foreground stroke color.
/// - `f32` - Normalized primary stroke width in logical pixels.
fn draw_icon_headphones(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let tint: Color = color.multiply_alpha(ICON_DUOTONE_ALPHA);
    let paint: (Color, f32) = (color, sw);
    icon_arc(
        dl,
        grid,
        (12.0, 12.2, 7.8, 7.8),
        (ICON_PI, 2.0 * ICON_PI),
        18,
        paint,
    );
    icon_seg(dl, grid, (4.2, 12.2), (4.2, 16.5), paint);
    icon_seg(dl, grid, (19.8, 12.2), (19.8, 16.5), paint);
    icon_rrect(dl, grid, (3.4, 13.4, 3.8, 6.4), 1.6, tint, (color, sw));
    icon_rrect(dl, grid, (16.8, 13.4, 3.8, 6.4), 1.6, tint, (color, sw));
}

/// Draws a crisp Bluetooth rune glyph (`24x24` optical grid).
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination display list.
/// - `(f32, f32, f32)` - Normalized `(origin_x, origin_y, unit_scale)` grid transform.
/// - `Color` - Foreground stroke color.
/// - `f32` - Normalized primary stroke width in logical pixels.
fn draw_icon_bluetooth(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    icon_seg(dl, grid, (12.0, 3.2), (12.0, 20.8), paint);
    icon_seg(dl, grid, (12.0, 3.2), (17.2, 7.8), paint);
    icon_seg(dl, grid, (17.2, 7.8), (6.8, 16.2), paint);
    icon_seg(dl, grid, (6.8, 7.8), (17.2, 16.2), paint);
    icon_seg(dl, grid, (17.2, 16.2), (12.0, 20.8), paint);
}

/// Draws crisp inward diagonal collapse arrows for minimizing a full-screen call (`24x24` optical grid).
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination display list.
/// - `(f32, f32, f32)` - Normalized `(origin_x, origin_y, unit_scale)` grid transform.
/// - `Color` - Foreground stroke color.
/// - `f32` - Normalized primary stroke width in logical pixels.
fn draw_icon_minimize_call(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    icon_seg(dl, grid, (19.5, 4.5), (14.0, 10.0), paint);
    icon_seg(dl, grid, (14.0, 5.5), (14.0, 10.0), paint);
    icon_seg(dl, grid, (14.0, 10.0), (18.5, 10.0), paint);
    icon_seg(dl, grid, (4.5, 19.5), (10.0, 14.0), paint);
    icon_seg(dl, grid, (5.5, 14.0), (10.0, 14.0), paint);
    icon_seg(dl, grid, (10.0, 14.0), (10.0, 18.5), paint);
}

/// Draws a crisp `24x24` optical-grid warning triangle with exclamation stem and dot.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination display list.
/// - `(f32, f32, f32)` - Normalized `(origin_x, origin_y, unit_scale)` grid transform.
/// - `Color` - Foreground stroke color.
/// - `f32` - Normalized primary stroke width in logical pixels.
fn draw_icon_warning(dl: &mut DisplayList, grid: (f32, f32, f32), color: Color, sw: f32) {
    let paint: (Color, f32) = (color, sw);
    icon_seg(dl, grid, (12.0, 3.6), (20.8, 19.6), paint);
    icon_seg(dl, grid, (20.8, 19.6), (3.2, 19.6), paint);
    icon_seg(dl, grid, (3.2, 19.6), (12.0, 3.6), paint);
    icon_seg(dl, grid, (12.0, 9.2), (12.0, 13.8), paint);
    dl.push(DrawCommand::Circle {
        center: icon_pt(grid, 12.0, 16.7),
        radius: (sw * 0.62).max(0.9),
        color,
    });
}

/// Draws an exquisite `24x24` optical-grid vector icon for `glyph` directly into `dl` inside `bounds`.
///
/// # Arguments
///
/// - `AppIconGlyph` - Vector icon identifier to draw.
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Foreground stroke and derived duotone tint color.
pub(crate) fn draw_exquisite_app_icon(
    glyph: AppIconGlyph,
    bounds: Rect,
    dl: &mut DisplayList,
    color: Color,
) {
    let metrics: ((f32, f32, f32), f32) = icon_grid_metrics(bounds);
    let grid: (f32, f32, f32) = metrics.0;
    let sw: f32 = metrics.1;
    match glyph {
        AppIconGlyph::Sidebar => draw_icon_sidebar(dl, grid, color, sw),
        AppIconGlyph::Files => draw_icon_files(dl, grid, color, sw),
        AppIconGlyph::Cpu => draw_icon_cpu(dl, grid, color, sw),
        AppIconGlyph::Gear => draw_icon_gear(dl, grid, color, sw),
        AppIconGlyph::Plus => draw_icon_plus(dl, grid, color, sw),
        AppIconGlyph::Chat => draw_icon_chat(dl, grid, color, sw),
        AppIconGlyph::Clock => draw_icon_clock(dl, grid, color, sw),
        AppIconGlyph::Memory => draw_icon_memory(dl, grid, color, sw),
        AppIconGlyph::Search => draw_icon_search(dl, grid, color, sw),
        AppIconGlyph::Replay => draw_icon_replay(dl, grid, color, sw),
        AppIconGlyph::Voice => draw_icon_voice(dl, grid, color, sw),
        AppIconGlyph::Volume => draw_icon_volume(dl, grid, color, sw),
        AppIconGlyph::Terminal => draw_icon_terminal(dl, grid, color, sw),
        AppIconGlyph::Swarm => draw_icon_swarm(dl, grid, color, sw),
        AppIconGlyph::Rules => draw_icon_rules(dl, grid, color, sw),
        AppIconGlyph::Plugins => draw_icon_plugins(dl, grid, color, sw),
        AppIconGlyph::Palette => draw_icon_palette(dl, grid, color, sw),
        AppIconGlyph::Lock => draw_icon_lock(dl, grid, color, sw),
        AppIconGlyph::Sparkles => draw_icon_sparkles(dl, grid, color, sw),
        AppIconGlyph::Sun => draw_icon_sun(dl, grid, color, sw),
        AppIconGlyph::Moon => draw_icon_moon(dl, grid, color, sw),
        AppIconGlyph::Refresh => draw_icon_refresh(dl, grid, color, sw),
        AppIconGlyph::Close => draw_icon_close(dl, grid, color, sw),
        AppIconGlyph::Menu => draw_icon_menu(dl, grid, color, sw),
        AppIconGlyph::Trash => draw_icon_trash(dl, grid, color, sw),
        AppIconGlyph::Export => draw_icon_export(dl, grid, color, sw),
    }
}

/// Draws an exquisite `24x24` optical-grid vector icon resolved from a lowercase string `key` into `dl`.
///
/// # Arguments
///
/// - `&str` - Icon lookup key such as `"analytics"`, `"copy"`, `"chevron_right"`, `"chevron_down"`, `"phone"`, `"phone_off"`, `"mic_off"`, or any `AppIconGlyph` key.
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Foreground stroke and derived duotone tint color.
pub(crate) fn draw_exquisite_icon_by_key(
    key: &str,
    bounds: Rect,
    dl: &mut DisplayList,
    color: Color,
) {
    let metrics: ((f32, f32, f32), f32) = icon_grid_metrics(bounds);
    let grid: (f32, f32, f32) = metrics.0;
    let sw: f32 = metrics.1;
    let normalized: String = key.trim().to_ascii_lowercase();
    match normalized.as_str() {
        ICON_KEY_ANALYTICS => draw_icon_analytics(dl, grid, color, sw),
        ICON_KEY_COPY => draw_icon_copy(dl, grid, color, sw),
        ICON_KEY_CHEVRON_RIGHT => draw_icon_chevron_right(dl, grid, color, sw),
        ICON_KEY_CHEVRON_DOWN => draw_icon_chevron_down(dl, grid, color, sw),
        ICON_KEY_CHECK => draw_icon_check(dl, grid, color, sw),
        ICON_KEY_SEND => draw_icon_send(dl, grid, color, sw),
        ICON_KEY_PHONE => draw_icon_phone(dl, grid, color, sw),
        ICON_KEY_PHONE_OFF => draw_icon_phone_off(dl, grid, color, sw),
        ICON_KEY_MIC_OFF => draw_icon_mic_off(dl, grid, color, sw),
        ICON_KEY_VOLUME_OFF => draw_icon_volume_off(dl, grid, color, sw),
        ICON_KEY_EARPIECE => draw_icon_earpiece(dl, grid, color, sw),
        ICON_KEY_HEADPHONES => draw_icon_headphones(dl, grid, color, sw),
        ICON_KEY_BLUETOOTH => draw_icon_bluetooth(dl, grid, color, sw),
        ICON_KEY_MINIMIZE_CALL => draw_icon_minimize_call(dl, grid, color, sw),
        ICON_KEY_SIDEBAR => draw_icon_sidebar(dl, grid, color, sw),
        ICON_KEY_FILES => draw_icon_files(dl, grid, color, sw),
        ICON_KEY_CPU | ICON_KEY_MODELS => draw_icon_cpu(dl, grid, color, sw),
        ICON_KEY_GEAR | ICON_KEY_SETTINGS => draw_icon_gear(dl, grid, color, sw),
        ICON_KEY_PLUS => draw_icon_plus(dl, grid, color, sw),
        ICON_KEY_CHAT => draw_icon_chat(dl, grid, color, sw),
        ICON_KEY_CLOCK => draw_icon_clock(dl, grid, color, sw),
        ICON_KEY_MEMORY => draw_icon_memory(dl, grid, color, sw),
        ICON_KEY_SEARCH => draw_icon_search(dl, grid, color, sw),
        ICON_KEY_REPLAY => draw_icon_replay(dl, grid, color, sw),
        ICON_KEY_VOICE => draw_icon_voice(dl, grid, color, sw),
        ICON_KEY_VOLUME => draw_icon_volume(dl, grid, color, sw),
        ICON_KEY_TERMINAL => draw_icon_terminal(dl, grid, color, sw),
        ICON_KEY_SWARM => draw_icon_swarm(dl, grid, color, sw),
        ICON_KEY_RULES => draw_icon_rules(dl, grid, color, sw),
        ICON_KEY_PLUGINS => draw_icon_plugins(dl, grid, color, sw),
        ICON_KEY_PALETTE => draw_icon_palette(dl, grid, color, sw),
        ICON_KEY_LOCK => draw_icon_lock(dl, grid, color, sw),
        ICON_KEY_SPARKLES => draw_icon_sparkles(dl, grid, color, sw),
        ICON_KEY_SUN => draw_icon_sun(dl, grid, color, sw),
        ICON_KEY_MOON => draw_icon_moon(dl, grid, color, sw),
        ICON_KEY_REFRESH => draw_icon_refresh(dl, grid, color, sw),
        ICON_KEY_CLOSE => draw_icon_close(dl, grid, color, sw),
        ICON_KEY_MENU => draw_icon_menu(dl, grid, color, sw),
        ICON_KEY_TRASH => draw_icon_trash(dl, grid, color, sw),
        ICON_KEY_EXPORT => draw_icon_export(dl, grid, color, sw),
        ICON_KEY_CAMERA => draw_icon_camera(dl, grid, color, sw),
        ICON_KEY_FLIP_CAMERA => draw_icon_flip_camera(dl, grid, color, sw),
        ICON_KEY_SCREEN_SHARE => draw_icon_screen_share(dl, grid, color, sw),
        ICON_KEY_WARNING => draw_icon_warning(dl, grid, color, sw),
        _ => draw_icon_sparkles(dl, grid, color, sw),
    }
}
