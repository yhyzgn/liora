//! Chart Shape module.
//!
//! This public module implements the Liora SVG/path shape helpers for line and area chart rendering. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy.
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes.
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate.

use crate::chart::ChartLineStyle;
use gpui::{LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, point, px};
use std::borrow::Cow;

fn is_finite_point(point: Point<Pixels>) -> bool {
    point.x.as_f32().is_finite() && point.y.as_f32().is_finite()
}

// Filter invalid coordinates before building the native contour.
fn finite_path_points(points: &[Point<Pixels>]) -> Cow<'_, [Point<Pixels>]> {
    let Some(first_bad) = points.iter().position(|p| !is_finite_point(*p)) else {
        return Cow::Borrowed(points);
    };
    // Size the only scratch buffer exactly and copy the verified prefix in bulk.
    let tail = points[first_bad + 1..]
        .iter()
        .copied()
        .filter(|p| is_finite_point(*p));
    let mut valid = Vec::with_capacity(first_bad + tail.clone().count());
    valid.extend_from_slice(&points[..first_bad]);
    valid.extend(tail);
    Cow::Owned(valid)
}

/// Performs the finite line points operation used by this component.
pub fn finite_line_points(points: impl IntoIterator<Item = (f32, f32)>) -> Vec<Point<Pixels>> {
    points
        .into_iter()
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .map(|(x, y)| point(px(x), px(y)))
        .collect()
}

/// Builds a filled area closed against the supplied baseline.
/// Non-finite samples are skipped and an invalid baseline yields no path.
pub fn area_path(points: &[Point<Pixels>], baseline_y: Pixels) -> Option<gpui::Path> {
    if !baseline_y.as_f32().is_finite() {
        return None;
    }
    let points = finite_path_points(points);
    let first = *points.first()?;
    let last = *points.last()?;
    let mut builder = PathBuilder::fill();
    builder.move_to(point(first.x, baseline_y));
    builder.line_to(first);
    for point in points.iter().skip(1) {
        builder.line_to(*point);
    }
    builder.line_to(point(last.x, baseline_y));
    builder.close();
    builder.build().ok()
}

/// Closes a smooth curve against the supplied baseline.
/// Two samples use a straight segment to avoid extrapolating endpoints.
pub fn smooth_area_path(points: &[Point<Pixels>], baseline_y: Pixels) -> Option<gpui::Path> {
    if !baseline_y.as_f32().is_finite() {
        return None;
    }
    let points = finite_path_points(points);
    let first = *points.first()?;
    let last = *points.last()?;
    let mut builder = PathBuilder::fill();
    builder.move_to(point(first.x, baseline_y));
    builder.line_to(first);
    append_smooth_segments(&mut builder, points.as_ref());
    builder.line_to(point(last.x, baseline_y));
    builder.close();
    builder.build().ok()
}

/// Builds a smooth stroke with round caps and joins.
/// The short form always uses a solid line.
pub fn smooth_line_path(points: &[Point<Pixels>], stroke_width: Pixels) -> Option<gpui::Path> {
    smooth_line_path_with_style(points, stroke_width, ChartLineStyle::Solid, None)
}

/// Builds a smooth stroke with an optional custom dash pattern.
/// An explicit pattern overrides the preset, even when the pattern is empty.
pub fn smooth_line_path_with_style(
    points: &[Point<Pixels>],
    stroke_width: Pixels,
    line_style: ChartLineStyle,
    dash_pattern: Option<&[Pixels]>,
) -> Option<gpui::Path> {
    let points = finite_path_points(points);
    let first = *points.first()?;
    let mut builder = chart_stroke_builder(stroke_width, line_style, dash_pattern);
    builder.move_to(first);
    append_smooth_segments(&mut builder, points.as_ref());
    builder.build().ok()
}

fn chart_stroke_builder(
    stroke_width: Pixels,
    line_style: ChartLineStyle,
    dash_pattern: Option<&[Pixels]>,
) -> PathBuilder {
    // GPUI expands round caps and joins into a winding outline when the path is built.
    let options = StrokeOptions {
        line_width: stroke_width.as_f32(),
        line_join: LineJoin::Round,
        line_cap: LineCap::Round,
        ..Default::default()
    };

    let builder = PathBuilder::stroke(stroke_width).with_style(PathStyle::Stroke(options));
    // GPUI copies the pattern into its builder. Keep presets on the stack.
    match (dash_pattern, line_style) {
        (Some([]), _) | (None, ChartLineStyle::Solid) => builder,
        (Some(pattern), _) => builder.dash_array(pattern),
        (None, ChartLineStyle::Dashed) => {
            builder.dash_array(&[stroke_width * 3.0, stroke_width * 2.0])
        }
        (None, ChartLineStyle::Dotted) => builder.dash_array(&[stroke_width, stroke_width * 1.8]),
    }
}

fn append_smooth_segments(builder: &mut PathBuilder, points: &[Point<Pixels>]) {
    if points.len() < 2 {
        return;
    }

    if points.len() == 2 {
        builder.line_to(points[1]);
        return;
    }

    for index in 0..points.len() - 1 {
        let p0 = if index == 0 {
            points[index]
        } else {
            points[index - 1]
        };
        let p1 = points[index];
        let p2 = points[index + 1];
        let p3 = points.get(index + 2).copied().unwrap_or(p2);
        let (control_a, control_b) = catmull_rom_controls(p0, p1, p2, p3);
        builder.cubic_bezier_to(p2, control_a, control_b);
    }
}

fn catmull_rom_controls(
    p0: Point<Pixels>,
    p1: Point<Pixels>,
    p2: Point<Pixels>,
    p3: Point<Pixels>,
) -> (Point<Pixels>, Point<Pixels>) {
    const TENSION: f32 = 1.0;
    let scale = TENSION / 6.0;
    (
        point(
            px(p1.x.as_f32() + (p2.x.as_f32() - p0.x.as_f32()) * scale),
            px(p1.y.as_f32() + (p2.y.as_f32() - p0.y.as_f32()) * scale),
        ),
        point(
            px(p2.x.as_f32() - (p3.x.as_f32() - p1.x.as_f32()) * scale),
            px(p2.y.as_f32() - (p3.y.as_f32() - p1.y.as_f32()) * scale),
        ),
    )
}

/// Builds a wider stroke to paint behind the primary line.
/// The extra width covers both edges regardless of smoothing.
pub fn line_soft_edge_path(
    points: &[Point<Pixels>],
    stroke_width: Pixels,
    smooth: bool,
) -> Option<gpui::Path> {
    let soft_width = px((stroke_width.as_f32() + 1.2).max(stroke_width.as_f32()));
    line_soft_edge_path_with_style(points, soft_width, smooth, ChartLineStyle::Solid, None)
}

/// Builds a styled background stroke at the requested edge width.
/// The caller supplies the full width, including any extra edge coverage.
pub fn line_soft_edge_path_with_style(
    points: &[Point<Pixels>],
    stroke_width: Pixels,
    smooth: bool,
    line_style: ChartLineStyle,
    dash_pattern: Option<&[Pixels]>,
) -> Option<gpui::Path> {
    if smooth {
        smooth_line_path_with_style(points, stroke_width, line_style, dash_pattern)
    } else {
        line_path_with_style(points, stroke_width, line_style, dash_pattern)
    }
}

/// Builds a solid polyline from the finite samples.
/// Adjacent samples remain connected across omitted invalid values.
pub fn line_path(points: &[Point<Pixels>], stroke_width: Pixels) -> Option<gpui::Path> {
    line_path_with_style(points, stroke_width, ChartLineStyle::Solid, None)
}

/// Builds a polyline with the selected cap and dash geometry.
/// The explicit dash pattern takes precedence over the line style.
pub fn line_path_with_style(
    points: &[Point<Pixels>],
    stroke_width: Pixels,
    line_style: ChartLineStyle,
    dash_pattern: Option<&[Pixels]>,
) -> Option<gpui::Path> {
    let points = finite_path_points(points);
    let first = *points.first()?;
    let mut builder = chart_stroke_builder(stroke_width, line_style, dash_pattern);
    builder.move_to(first);
    for point in points.iter().skip(1) {
        builder.line_to(*point);
    }
    builder.build().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reusing_a_contour_does_not_reuse_device_scale_or_clip_tiles() {
        use gpui::{Bounds, ContentMask, PaintedPath};
        let points = finite_line_points([(5., 20.), (100., 10.), (195., 20.)]);
        let path = smooth_line_path(&points, px(2.)).unwrap();
        let tiles = |scale, left, right| {
            let mask = ContentMask {
                bounds: Bounds::from_corners(point(px(left), px(0.)), point(px(right), px(30.))),
            };
            PaintedPath::new(path.clone(), scale, mask, gpui::black().into()).tile_count()
        };
        // The same immutable contour can be binned repeatedly for different views.
        let full = tiles(1., 0., 200.);
        assert!(full > 0);
        assert!(tiles(2., 0., 200.) > full);
        assert!(tiles(1., 0., 20.) < full);
        assert_eq!(tiles(2., 300., 400.), 0);
        assert_eq!(tiles(1., 0., 200.), full);
    }

    #[test]
    fn dense_contours_borrow_clean_input_and_allocate_only_the_valid_points() {
        for len in [1_000, 10_000, 100_000] {
            let mut points: Vec<_> = (0..len).map(|i| point(px(i as f32), px(10.))).collect();
            let clean = finite_path_points(&points);
            assert!(matches!(clean, Cow::Borrowed(_)));
            assert_eq!(clean.as_ptr(), points.as_ptr());
            // One missing point in a dense contour must not cause geometric Vec growth.
            points[len / 2].y = px(f32::NAN);
            let Cow::Owned(filtered) = finite_path_points(&points) else {
                panic!("expected a filtered buffer");
            };
            assert_eq!(filtered.len(), len - 1);
            assert_eq!(filtered.capacity(), len - 1);
            assert_eq!(filtered[len / 2], points[len / 2 + 1]);
        }
    }

    #[test]
    fn finite_line_points_drop_invalid_coordinates() {
        let points = finite_line_points([(0.0, 1.0), (f32::NAN, 2.0), (2.0, f32::INFINITY)]);
        assert_eq!(points.len(), 1);
        assert_eq!(points[0], point(px(0.0), px(1.0)));
    }

    #[test]
    fn area_path_requires_at_least_one_point() {
        assert!(area_path(&[], px(10.0)).is_none());
        assert!(
            area_path(
                &[point(px(0.0), px(1.0)), point(px(2.0), px(3.0))],
                px(10.0)
            )
            .is_some()
        );
    }

    #[test]
    fn smooth_area_path_requires_at_least_one_point() {
        assert!(smooth_area_path(&[], px(10.0)).is_none());
        assert!(
            smooth_area_path(
                &[
                    point(px(0.0), px(1.0)),
                    point(px(2.0), px(3.0)),
                    point(px(4.0), px(2.0))
                ],
                px(10.0)
            )
            .is_some()
        );
    }

    #[test]
    fn smooth_line_path_requires_at_least_one_point() {
        assert!(smooth_line_path(&[], px(2.0)).is_none());
        assert!(
            smooth_line_path(&[point(px(0.0), px(0.0)), point(px(1.0), px(1.0))], px(2.0))
                .is_some()
        );
    }

    #[test]
    fn line_path_requires_at_least_one_point() {
        assert!(line_path(&[], px(2.0)).is_none());
        assert!(line_path(&[point(px(0.0), px(0.0)), point(px(1.0), px(1.0))], px(2.0)).is_some());
    }
}
