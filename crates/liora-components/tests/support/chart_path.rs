//! Geometry checks shared by both public chart test suites.
//! Measure fills in logical pixels, independent of GPU antialiasing.

#[path = "../../src/path_test_support.rs"]
mod path_test_support;
pub(super) use path_test_support::geometry;

pub(super) fn fill_area(path: &gpui::Path) -> f64 {
    // Green's theorem gives the area of these simple contours as ∮ x dy.
    // Simpson's rule is exact for the cubic integrand of each quadratic.
    let (_, curves) = geometry(path);
    curves
        .iter()
        .map(|curve| {
            let x0 = f64::from(curve.p0.x);
            let x1 = f64::from(curve.p1.x);
            let mid = x0 + 0.5 * f64::from(curve.b.x) + 0.25 * f64::from(curve.a.x);
            let dy = f64::from(curve.b.y);
            let delta = f64::from(curve.a.y);
            f64::from(curve.sign) * (x0 * dy + 4.0 * mid * (dy + delta) + x1 * (dy + 2.0 * delta))
                / 6.0
        })
        .sum::<f64>()
        .abs()
}
