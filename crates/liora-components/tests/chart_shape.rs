#[path = "support/chart_path.rs"]
mod chart_path;

use chart_path::{fill_area, geometry};
use gpui::{Bounds, Path, Pixels, Point, point, px};
use liora_components::{
    ChartLineStyle, area_path, line_path, line_path_with_style, line_soft_edge_path,
    line_soft_edge_path_with_style, smooth_area_path, smooth_line_path,
    smooth_line_path_with_style,
};
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

const EPS: f32 = 0.05;

fn p(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

fn close(actual: f32, expected: f32, tolerance: f32, label: &str) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= tolerance,
        "{label}: expected {expected}, got {actual}"
    );
}

fn finite_bounds(bounds: Bounds<Pixels>, label: &str) {
    let values = [
        bounds.origin.x.as_f32(),
        bounds.origin.y.as_f32(),
        bounds.size.width.as_f32(),
        bounds.size.height.as_f32(),
    ];
    assert!(
        values.iter().all(|value| value.is_finite()),
        "{label}: non-finite bounds {values:?}"
    );
    assert!(
        bounds.size.width.as_f32() >= 0.0 && bounds.size.height.as_f32() >= 0.0,
        "{label}: negative bounds size {values:?}"
    );
}

fn outline(path: &Path, label: &str) -> Bounds<Pixels> {
    let (bounds, curves) = geometry(path);
    finite_bounds(bounds, label);
    assert!(!curves.is_empty(), "{label}: expected a painted contour");

    // GPUI splits contours at their extrema, so their endpoints must span the bounds.
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for point in curves.iter().flat_map(|curve| [curve.p0, curve.p1]) {
        assert!(
            point.x.is_finite() && point.y.is_finite(),
            "{label}: non-finite endpoint"
        );
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    close(bounds.origin.x.as_f32(), min_x, 0.001, label);
    close(bounds.origin.y.as_f32(), min_y, 0.001, label);
    close(bounds.size.width.as_f32(), max_x - min_x, 0.001, label);
    close(bounds.size.height.as_f32(), max_y - min_y, 0.001, label);
    bounds
}

fn bounds(path: &Path, left: f32, top: f32, width: f32, height: f32, label: &str) {
    let bounds = outline(path, label);
    close(bounds.origin.x.as_f32(), left, EPS, label);
    close(bounds.origin.y.as_f32(), top, EPS, label);
    close(bounds.size.width.as_f32(), width, EPS, label);
    close(bounds.size.height.as_f32(), height, EPS, label);
}

fn bounds_match(actual: &Path, expected: &Path, tolerance: f32, label: &str) {
    let actual_bounds = geometry(actual).0;
    let expected_bounds = geometry(expected).0;
    close(
        actual_bounds.origin.x.as_f32(),
        expected_bounds.origin.x.as_f32(),
        tolerance,
        label,
    );
    close(
        actual_bounds.origin.y.as_f32(),
        expected_bounds.origin.y.as_f32(),
        tolerance,
        label,
    );
    close(
        actual_bounds.size.width.as_f32(),
        expected_bounds.size.width.as_f32(),
        tolerance,
        label,
    );
    close(
        actual_bounds.size.height.as_f32(),
        expected_bounds.size.height.as_f32(),
        tolerance,
        label,
    );
}

fn same_outline(expected: Option<Path>, actual: Option<Path>, label: &str) -> TestResult {
    let expected = expected.ok_or_else(|| format!("{label}: expected finite path"))?;
    let actual = actual.ok_or_else(|| format!("{label}: expected filtered path"))?;
    outline(&expected, label);
    outline(&actual, label);
    assert_eq!(
        geometry(&expected),
        geometry(&actual),
        "{label}: filtered contour changed"
    );
    Ok(())
}

#[test]
fn nonfinite_points_and_baseline_are_filtered_before_path_building() -> TestResult {
    let finite = [p(0.0, 10.0), p(10.0, 20.0), p(20.0, 10.0)];
    let mixed = [
        p(0.0, 10.0),
        p(f32::NAN, 25.0),
        p(10.0, 20.0),
        p(15.0, f32::INFINITY),
        p(20.0, 10.0),
    ];
    let invalid = [p(f32::NAN, 0.0), p(0.0, f32::NEG_INFINITY)];

    same_outline(
        area_path(&finite, px(30.0)),
        area_path(&mixed, px(30.0)),
        "area_path",
    )?;
    same_outline(
        smooth_area_path(&finite, px(30.0)),
        smooth_area_path(&mixed, px(30.0)),
        "smooth_area_path",
    )?;
    same_outline(
        line_path(&finite, px(4.0)),
        line_path(&mixed, px(4.0)),
        "line_path",
    )?;
    same_outline(
        line_path_with_style(&finite, px(4.0), ChartLineStyle::Dashed, None),
        line_path_with_style(&mixed, px(4.0), ChartLineStyle::Dashed, None),
        "line_path_with_style",
    )?;
    same_outline(
        smooth_line_path(&finite, px(4.0)),
        smooth_line_path(&mixed, px(4.0)),
        "smooth_line_path",
    )?;
    same_outline(
        smooth_line_path_with_style(&finite, px(4.0), ChartLineStyle::Dotted, None),
        smooth_line_path_with_style(&mixed, px(4.0), ChartLineStyle::Dotted, None),
        "smooth_line_path_with_style",
    )?;
    same_outline(
        line_soft_edge_path(&finite, px(4.0), false),
        line_soft_edge_path(&mixed, px(4.0), false),
        "line_soft_edge_path",
    )?;
    same_outline(
        line_soft_edge_path_with_style(&finite, px(4.0), true, ChartLineStyle::Dashed, None),
        line_soft_edge_path_with_style(&mixed, px(4.0), true, ChartLineStyle::Dashed, None),
        "line_soft_edge_path_with_style",
    )?;

    for (label, path) in [
        ("area_path", area_path(&invalid, px(30.0))),
        ("smooth_area_path", smooth_area_path(&invalid, px(30.0))),
        ("line_path", line_path(&invalid, px(4.0))),
        (
            "line_path_with_style",
            line_path_with_style(&invalid, px(4.0), ChartLineStyle::Solid, None),
        ),
        ("smooth_line_path", smooth_line_path(&invalid, px(4.0))),
        (
            "smooth_line_path_with_style",
            smooth_line_path_with_style(&invalid, px(4.0), ChartLineStyle::Dashed, None),
        ),
        (
            "line_soft_edge_path",
            line_soft_edge_path(&invalid, px(4.0), false),
        ),
        (
            "line_soft_edge_path_with_style",
            line_soft_edge_path_with_style(&invalid, px(4.0), true, ChartLineStyle::Solid, None),
        ),
    ] {
        assert!(
            path.is_none(),
            "{label}: expected no path for non-finite points"
        );
    }
    for (label, path) in [
        ("area_path", area_path(&finite, px(f32::NAN))),
        (
            "smooth_area_path",
            smooth_area_path(&finite, px(f32::INFINITY)),
        ),
        ("area_path", area_path(&finite, px(f32::NEG_INFINITY))),
    ] {
        assert!(
            path.is_none(),
            "{label}: expected no path for non-finite baseline"
        );
    }
    Ok(())
}

#[test]
fn area_paths_close_baseline_and_handle_flat_duplicate_and_monotonic_points() -> TestResult {
    let ascending = [p(0.0, 10.0), p(5.0, 20.0), p(10.0, 10.0)];
    let descending = [p(20.0, 10.0), p(15.0, 20.0), p(10.0, 10.0)];
    let flat = [p(0.0, 15.0), p(10.0, 15.0), p(20.0, 15.0)];
    let duplicate_x = [p(0.0, 20.0), p(5.0, 10.0), p(5.0, 20.0), p(10.0, 10.0)];
    let duplicate_point = [p(0.0, 20.0), p(5.0, 10.0), p(5.0, 10.0), p(10.0, 20.0)];
    let cases: [(&str, &[Point<Pixels>], Pixels, (f32, f32, f32, f32), f64); 6] = [
        (
            "ascending area",
            &ascending,
            px(30.0),
            (0.0, 10.0, 10.0, 20.0),
            150.0,
        ),
        (
            "above-baseline area",
            &ascending,
            px(5.0),
            (0.0, 5.0, 10.0, 15.0),
            100.0,
        ),
        (
            "descending area",
            &descending,
            px(30.0),
            (10.0, 10.0, 10.0, 20.0),
            150.0,
        ),
        ("flat area", &flat, px(30.0), (0.0, 15.0, 20.0, 15.0), 300.0),
        (
            "duplicate-x area",
            &duplicate_x,
            px(30.0),
            (0.0, 10.0, 10.0, 20.0),
            150.0,
        ),
        (
            "duplicate-point area",
            &duplicate_point,
            px(30.0),
            (0.0, 10.0, 10.0, 20.0),
            150.0,
        ),
    ];

    for (label, points, baseline, (left, top, width, height), expected_area) in cases {
        let path = area_path(points, baseline).ok_or_else(|| format!("{label}: expected path"))?;
        bounds(&path, left, top, width, height, label);
        let area = fill_area(&path);
        assert!(
            (area - expected_area).abs() <= 0.01,
            "{label}: expected area {expected_area}, got {area}"
        );
    }
    Ok(())
}

#[test]
fn empty_and_one_point_paths_have_finite_degenerate_geometry() -> TestResult {
    let empty: &[Point<Pixels>] = &[];
    for (label, path) in [
        ("area", area_path(empty, px(30.0))),
        ("smooth area", smooth_area_path(empty, px(30.0))),
        ("line", line_path(empty, px(4.0))),
        (
            "styled line",
            line_path_with_style(empty, px(4.0), ChartLineStyle::Dashed, None),
        ),
        ("smooth line", smooth_line_path(empty, px(4.0))),
        (
            "styled smooth line",
            smooth_line_path_with_style(empty, px(4.0), ChartLineStyle::Dotted, None),
        ),
        ("soft line", line_soft_edge_path(empty, px(4.0), false)),
        (
            "styled soft line",
            line_soft_edge_path_with_style(empty, px(4.0), true, ChartLineStyle::Solid, None),
        ),
    ] {
        assert!(path.is_none(), "{label}: expected no path for empty points");
    }

    let single = [p(5.0, 10.0)];
    for (label, path) in [
        ("one-point area", area_path(&single, px(30.0))),
        ("one-point smooth area", smooth_area_path(&single, px(30.0))),
    ] {
        let path = path.ok_or_else(|| format!("{label}: expected degenerate path"))?;
        finite_bounds(geometry(&path).0, label);
        // A single sample can trace a vertical segment twice but must paint no area.
        assert_eq!(fill_area(&path), 0.0, "{label}: expected empty fill");
        assert_eq!(
            geometry(&path).0.size.width,
            px(0.0),
            "{label}: expected zero width"
        );
    }
    for (label, path) in [
        ("one-point line", line_path(&single, px(4.0))),
        ("one-point smooth line", smooth_line_path(&single, px(4.0))),
        (
            "one-point soft line",
            line_soft_edge_path(&single, px(4.0), false),
        ),
        (
            "one-point styled line",
            line_path_with_style(&single, px(4.0), ChartLineStyle::Dashed, None),
        ),
    ] {
        let path = path.ok_or_else(|| format!("{label}: expected degenerate path"))?;
        finite_bounds(geometry(&path).0, label);
        assert!(
            geometry(&path).1.is_empty(),
            "{label}: expected no stroke curves"
        );
    }
    Ok(())
}

#[test]
fn smooth_paths_cover_two_point_flat_and_duplicate_segments() -> TestResult {
    let two = [p(0.0, 10.0), p(10.0, 20.0)];
    let straight = area_path(&two, px(30.0)).ok_or("expected straight two-point area")?;
    let smooth = smooth_area_path(&two, px(30.0)).ok_or("expected smooth two-point area")?;
    same_outline(Some(straight), Some(smooth), "two-point area fallback")?;
    let straight = line_path(&two, px(4.0)).ok_or("expected straight two-point line")?;
    let smooth = smooth_line_path(&two, px(4.0)).ok_or("expected smooth two-point line")?;
    same_outline(Some(straight), Some(smooth), "two-point line fallback")?;

    let flat = [p(0.0, 15.0), p(10.0, 15.0), p(20.0, 15.0)];
    let path = smooth_area_path(&flat, px(30.0)).ok_or("expected smooth flat area")?;
    bounds(&path, 0.0, 15.0, 20.0, 15.0, "smooth flat area");
    let area = fill_area(&path);
    assert!((area - 300.0).abs() <= 0.05, "smooth flat area: got {area}");
    let path = smooth_line_path(&flat, px(4.0)).ok_or("expected smooth flat line")?;
    bounds(&path, -2.0, 13.0, 24.0, 4.0, "smooth flat line");

    let duplicate_x = [p(0.0, 20.0), p(5.0, 10.0), p(5.0, 20.0), p(10.0, 10.0)];
    let path =
        smooth_area_path(&duplicate_x, px(30.0)).ok_or("expected smooth duplicate-x area")?;
    bounds(&path, 0.0, 10.0, 10.0, 20.0, "smooth duplicate-x area");
    let area = fill_area(&path);
    assert!(
        (area - 150.0).abs() <= 0.05,
        "smooth duplicate-x area: got {area}"
    );
    let path = smooth_line_path(&duplicate_x, px(4.0)).ok_or("expected smooth duplicate-x line")?;
    let extent = outline(&path, "smooth duplicate-x line");
    assert!(extent.left() <= px(-1.9) && extent.right() >= px(11.9));
    assert!(extent.top() <= px(8.1) && extent.bottom() >= px(21.9));
    Ok(())
}

#[test]
fn line_paths_keep_flat_duplicate_thickness_styles_and_soft_edges() -> TestResult {
    let flat = [p(0.0, 15.0), p(10.0, 15.0), p(20.0, 15.0)];
    let solid = line_path(&flat, px(4.0)).ok_or("expected solid flat line")?;
    let solid_bounds = outline(&solid, "solid flat line");
    bounds(&solid, -2.0, 13.0, 24.0, 4.0, "solid flat line");

    let vertical = [p(5.0, 10.0), p(5.0, 20.0)];
    let path = line_path(&vertical, px(4.0)).ok_or("expected vertical flat line")?;
    let extent = outline(&path, "vertical flat line");
    close(extent.size.width.as_f32(), 4.0, EPS, "vertical width");
    let height = extent.size.height.as_f32();
    assert!(
        (13.9..=14.1).contains(&height),
        "vertical height: got {height}"
    );
    assert!(extent.top() <= px(10.0) && extent.bottom() >= px(20.0));

    let duplicate_x = [p(0.0, 20.0), p(5.0, 10.0), p(5.0, 20.0), p(10.0, 10.0)];
    let path = line_path(&duplicate_x, px(4.0)).ok_or("expected duplicate-x line")?;
    let extent = outline(&path, "duplicate-x line");
    assert!(extent.left() <= px(-1.9) && extent.right() >= px(11.9));
    assert!(extent.top() <= px(8.1) && extent.bottom() >= px(21.9));

    let dashed = line_path_with_style(&flat, px(4.0), ChartLineStyle::Dashed, None)
        .ok_or("expected dashed flat line")?;
    let dotted = line_path_with_style(&flat, px(4.0), ChartLineStyle::Dotted, None)
        .ok_or("expected dotted flat line")?;
    let custom = line_path_with_style(
        &flat,
        px(4.0),
        ChartLineStyle::Solid,
        Some(&[px(8.0), px(2.0)]),
    )
    .ok_or("expected custom-dash flat line")?;
    let custom_dashed = line_path_with_style(
        &flat,
        px(4.0),
        ChartLineStyle::Dashed,
        Some(&[px(8.0), px(2.0)]),
    )
    .ok_or("expected custom-dash override line")?;
    for (label, path) in [
        ("dashed flat line", &dashed),
        ("dotted flat line", &dotted),
        ("custom-dash flat line", &custom),
    ] {
        bounds(
            path,
            -2.0,
            13.0,
            geometry(path).0.size.width.as_f32(),
            4.0,
            label,
        );
    }
    assert!(geometry(&dashed).0.size.width < solid_bounds.size.width);
    assert!(geometry(&dotted).0.size.width < solid_bounds.size.width);
    assert!(geometry(&custom).0.size.width < solid_bounds.size.width);
    bounds_match(&custom_dashed, &custom, 0.01, "custom dash overrides style");

    let smooth_solid = smooth_line_path(&flat, px(4.0)).ok_or("expected smooth flat line")?;
    let smooth_dashed = smooth_line_path_with_style(&flat, px(4.0), ChartLineStyle::Dashed, None)
        .ok_or("expected smooth dashed line")?;
    let smooth_bounds = outline(&smooth_solid, "smooth flat line");
    assert!(outline(&smooth_dashed, "smooth dashed line").size.width < smooth_bounds.size.width);

    let soft = line_soft_edge_path(&flat, px(4.0), false).ok_or("expected soft edge path")?;
    let soft_bounds = outline(&soft, "soft edge");
    assert!(
        soft_bounds.left() < solid_bounds.left()
            && soft_bounds.right() > solid_bounds.right()
            && soft_bounds.top() < solid_bounds.top()
            && soft_bounds.bottom() > solid_bounds.bottom()
    );
    close(
        soft_bounds.size.width.as_f32(),
        solid_bounds.size.width.as_f32() + 1.2,
        EPS,
        "soft edge width",
    );
    close(
        soft_bounds.size.height.as_f32(),
        solid_bounds.size.height.as_f32() + 1.2,
        EPS,
        "soft edge height",
    );
    let soft_smooth =
        line_soft_edge_path(&flat, px(4.0), true).ok_or("expected smooth soft edge")?;
    let soft_smooth_bounds = outline(&soft_smooth, "smooth soft edge");
    assert!(
        soft_smooth_bounds.size.width > smooth_bounds.size.width
            && soft_smooth_bounds.size.height > smooth_bounds.size.height
    );
    let soft_styled =
        line_soft_edge_path_with_style(&flat, px(4.0), false, ChartLineStyle::Dotted, None)
            .ok_or("expected styled soft edge")?;
    bounds(
        &soft_styled,
        -2.0,
        13.0,
        geometry(&soft_styled).0.size.width.as_f32(),
        4.0,
        "styled soft edge",
    );
    Ok(())
}
