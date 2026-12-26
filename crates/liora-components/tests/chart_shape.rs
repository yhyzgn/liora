use gpui::{Path, Pixels, Point, point, px};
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

fn finite_bounds(path: &Path<Pixels>, label: &str) {
    let bounds = path.bounds;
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

fn mesh(path: &Path<Pixels>, label: &str) {
    finite_bounds(path, label);
    assert!(
        !path.vertices.is_empty() && path.vertices.len() % 3 == 0,
        "{label}: expected triangle mesh"
    );

    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for vertex in &path.vertices {
        let x = vertex.xy_position.x.as_f32();
        let y = vertex.xy_position.y.as_f32();
        assert!(x.is_finite() && y.is_finite(), "{label}: non-finite vertex");
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }

    let bounds = path.bounds;
    close(bounds.origin.x.as_f32(), min_x, 0.001, label);
    close(bounds.origin.y.as_f32(), min_y, 0.001, label);
    close(bounds.size.width.as_f32(), max_x - min_x, 0.001, label);
    close(bounds.size.height.as_f32(), max_y - min_y, 0.001, label);
}

fn bounds(path: &Path<Pixels>, left: f32, top: f32, width: f32, height: f32, label: &str) {
    finite_bounds(path, label);
    let bounds = path.bounds;
    close(bounds.origin.x.as_f32(), left, EPS, label);
    close(bounds.origin.y.as_f32(), top, EPS, label);
    close(bounds.size.width.as_f32(), width, EPS, label);
    close(bounds.size.height.as_f32(), height, EPS, label);
}

fn bounds_match(actual: &Path<Pixels>, expected: &Path<Pixels>, tolerance: f32, label: &str) {
    let actual_bounds = actual.bounds;
    let expected_bounds = expected.bounds;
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

fn fill_area(path: &Path<Pixels>, label: &str) -> f64 {
    assert_eq!(
        path.vertices.len() % 3,
        0,
        "{label}: vertices must form triangles"
    );
    let mut area = 0.0_f64;
    for triangle in path.vertices.chunks_exact(3) {
        let a = triangle[0].xy_position;
        let b = triangle[1].xy_position;
        let c = triangle[2].xy_position;
        area += 0.5
            * ((b.x.as_f32() as f64 - a.x.as_f32() as f64)
                * (c.y.as_f32() as f64 - a.y.as_f32() as f64)
                - (c.x.as_f32() as f64 - a.x.as_f32() as f64)
                    * (b.y.as_f32() as f64 - a.y.as_f32() as f64));
    }
    area.abs()
}

fn same_fill(
    expected: Option<Path<Pixels>>,
    actual: Option<Path<Pixels>>,
    label: &str,
) -> TestResult {
    let expected = expected.ok_or_else(|| format!("{label}: expected finite path"))?;
    let actual = actual.ok_or_else(|| format!("{label}: expected filtered path"))?;
    mesh(&expected, label);
    mesh(&actual, label);
    assert_eq!(
        expected.vertices.len(),
        actual.vertices.len(),
        "{label}: filtered mesh changed"
    );
    bounds_match(&actual, &expected, 0.001, label);
    let expected_area = fill_area(&expected, label);
    let actual_area = fill_area(&actual, label);
    assert!(
        (actual_area - expected_area).abs() <= 0.001,
        "{label}: filtered fill area changed from {expected_area} to {actual_area}"
    );
    Ok(())
}

fn same_stroke(
    expected: Option<Path<Pixels>>,
    actual: Option<Path<Pixels>>,
    label: &str,
) -> TestResult {
    let expected = expected.ok_or_else(|| format!("{label}: expected finite path"))?;
    let actual = actual.ok_or_else(|| format!("{label}: expected filtered path"))?;
    mesh(&expected, label);
    mesh(&actual, label);
    assert_eq!(
        expected.vertices.len(),
        actual.vertices.len(),
        "{label}: filtered stroke changed"
    );
    bounds_match(&actual, &expected, 0.001, label);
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

    same_fill(
        area_path(&finite, px(30.0)),
        area_path(&mixed, px(30.0)),
        "area_path",
    )?;
    same_fill(
        smooth_area_path(&finite, px(30.0)),
        smooth_area_path(&mixed, px(30.0)),
        "smooth_area_path",
    )?;
    same_stroke(
        line_path(&finite, px(4.0)),
        line_path(&mixed, px(4.0)),
        "line_path",
    )?;
    same_stroke(
        line_path_with_style(&finite, px(4.0), ChartLineStyle::Dashed, None),
        line_path_with_style(&mixed, px(4.0), ChartLineStyle::Dashed, None),
        "line_path_with_style",
    )?;
    same_stroke(
        smooth_line_path(&finite, px(4.0)),
        smooth_line_path(&mixed, px(4.0)),
        "smooth_line_path",
    )?;
    same_stroke(
        smooth_line_path_with_style(&finite, px(4.0), ChartLineStyle::Dotted, None),
        smooth_line_path_with_style(&mixed, px(4.0), ChartLineStyle::Dotted, None),
        "smooth_line_path_with_style",
    )?;
    same_stroke(
        line_soft_edge_path(&finite, px(4.0), false),
        line_soft_edge_path(&mixed, px(4.0), false),
        "line_soft_edge_path",
    )?;
    same_stroke(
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
        mesh(&path, label);
        bounds(&path, left, top, width, height, label);
        let area = fill_area(&path, label);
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
        finite_bounds(&path, label);
        assert!(
            path.vertices.is_empty(),
            "{label}: expected no fill triangles"
        );
        assert_eq!(
            path.bounds.size.width,
            px(0.0),
            "{label}: expected zero width"
        );
        assert_eq!(
            path.bounds.size.height,
            px(0.0),
            "{label}: expected zero height"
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
        finite_bounds(&path, label);
        assert!(
            path.vertices.is_empty(),
            "{label}: expected no stroke triangles"
        );
    }
    Ok(())
}

#[test]
fn smooth_paths_cover_two_point_flat_and_duplicate_segments() -> TestResult {
    let two = [p(0.0, 10.0), p(10.0, 20.0)];
    let straight = area_path(&two, px(30.0)).ok_or("expected straight two-point area")?;
    let smooth = smooth_area_path(&two, px(30.0)).ok_or("expected smooth two-point area")?;
    same_fill(Some(straight), Some(smooth), "two-point area fallback")?;
    let straight = line_path(&two, px(4.0)).ok_or("expected straight two-point line")?;
    let smooth = smooth_line_path(&two, px(4.0)).ok_or("expected smooth two-point line")?;
    same_stroke(Some(straight), Some(smooth), "two-point line fallback")?;

    let flat = [p(0.0, 15.0), p(10.0, 15.0), p(20.0, 15.0)];
    let path = smooth_area_path(&flat, px(30.0)).ok_or("expected smooth flat area")?;
    mesh(&path, "smooth flat area");
    bounds(&path, 0.0, 15.0, 20.0, 15.0, "smooth flat area");
    let area = fill_area(&path, "smooth flat area");
    assert!((area - 300.0).abs() <= 0.05, "smooth flat area: got {area}");
    let path = smooth_line_path(&flat, px(4.0)).ok_or("expected smooth flat line")?;
    mesh(&path, "smooth flat line");
    bounds(&path, -2.0, 13.0, 24.0, 4.0, "smooth flat line");

    let duplicate_x = [p(0.0, 20.0), p(5.0, 10.0), p(5.0, 20.0), p(10.0, 10.0)];
    let path =
        smooth_area_path(&duplicate_x, px(30.0)).ok_or("expected smooth duplicate-x area")?;
    mesh(&path, "smooth duplicate-x area");
    bounds(&path, 0.0, 10.0, 10.0, 20.0, "smooth duplicate-x area");
    let area = fill_area(&path, "smooth duplicate-x area");
    assert!(
        (area - 150.0).abs() <= 0.05,
        "smooth duplicate-x area: got {area}"
    );
    let path = smooth_line_path(&duplicate_x, px(4.0)).ok_or("expected smooth duplicate-x line")?;
    mesh(&path, "smooth duplicate-x line");
    assert!(path.bounds.left() <= px(-1.9) && path.bounds.right() >= px(11.9));
    assert!(path.bounds.top() <= px(8.1) && path.bounds.bottom() >= px(21.9));
    Ok(())
}

#[test]
fn line_paths_keep_flat_duplicate_thickness_styles_and_soft_edges() -> TestResult {
    let flat = [p(0.0, 15.0), p(10.0, 15.0), p(20.0, 15.0)];
    let solid = line_path(&flat, px(4.0)).ok_or("expected solid flat line")?;
    mesh(&solid, "solid flat line");
    bounds(&solid, -2.0, 13.0, 24.0, 4.0, "solid flat line");

    let vertical = [p(5.0, 10.0), p(5.0, 20.0)];
    let path = line_path(&vertical, px(4.0)).ok_or("expected vertical flat line")?;
    mesh(&path, "vertical flat line");
    close(path.bounds.size.width.as_f32(), 4.0, EPS, "vertical width");
    let height = path.bounds.size.height.as_f32();
    assert!(
        (13.9..=14.1).contains(&height),
        "vertical height: got {height}"
    );
    assert!(path.bounds.top() <= px(10.0) && path.bounds.bottom() >= px(20.0));

    let duplicate_x = [p(0.0, 20.0), p(5.0, 10.0), p(5.0, 20.0), p(10.0, 10.0)];
    let path = line_path(&duplicate_x, px(4.0)).ok_or("expected duplicate-x line")?;
    mesh(&path, "duplicate-x line");
    assert!(path.bounds.left() <= px(-1.9) && path.bounds.right() >= px(11.9));
    assert!(path.bounds.top() <= px(8.1) && path.bounds.bottom() >= px(21.9));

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
        mesh(path, label);
        bounds(
            path,
            -2.0,
            13.0,
            path.bounds.size.width.as_f32(),
            4.0,
            label,
        );
    }
    assert!(dashed.bounds.size.width < solid.bounds.size.width);
    assert!(dotted.bounds.size.width < solid.bounds.size.width);
    assert!(custom.bounds.size.width < solid.bounds.size.width);
    bounds_match(&custom_dashed, &custom, 0.01, "custom dash overrides style");

    let smooth_solid = smooth_line_path(&flat, px(4.0)).ok_or("expected smooth flat line")?;
    let smooth_dashed = smooth_line_path_with_style(&flat, px(4.0), ChartLineStyle::Dashed, None)
        .ok_or("expected smooth dashed line")?;
    mesh(&smooth_solid, "smooth flat line");
    mesh(&smooth_dashed, "smooth dashed line");
    assert!(smooth_dashed.bounds.size.width < smooth_solid.bounds.size.width);

    let soft = line_soft_edge_path(&flat, px(4.0), false).ok_or("expected soft edge path")?;
    mesh(&soft, "soft edge");
    assert!(
        soft.bounds.left() < solid.bounds.left()
            && soft.bounds.right() > solid.bounds.right()
            && soft.bounds.top() < solid.bounds.top()
            && soft.bounds.bottom() > solid.bounds.bottom()
    );
    close(
        soft.bounds.size.width.as_f32(),
        solid.bounds.size.width.as_f32() + 1.2,
        EPS,
        "soft edge width",
    );
    close(
        soft.bounds.size.height.as_f32(),
        solid.bounds.size.height.as_f32() + 1.2,
        EPS,
        "soft edge height",
    );
    let soft_smooth =
        line_soft_edge_path(&flat, px(4.0), true).ok_or("expected smooth soft edge")?;
    mesh(&soft_smooth, "smooth soft edge");
    assert!(
        soft_smooth.bounds.size.width > smooth_solid.bounds.size.width
            && soft_smooth.bounds.size.height > smooth_solid.bounds.size.height
    );
    let soft_styled =
        line_soft_edge_path_with_style(&flat, px(4.0), false, ChartLineStyle::Dotted, None)
            .ok_or("expected styled soft edge")?;
    mesh(&soft_styled, "styled soft edge");
    bounds(
        &soft_styled,
        -2.0,
        13.0,
        soft_styled.bounds.size.width.as_f32(),
        4.0,
        "styled soft edge",
    );
    Ok(())
}
