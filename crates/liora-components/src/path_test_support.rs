//! Inspect GPUI's public renderer output at one device pixel per logical pixel.
//! Both component unit tests and public chart API tests use this geometry.

use gpui::{Bounds, ContentMask, PaintedPath, Path, PathCurve, Pixels, point, px};

// A curve may belong to several tiles. Count it once when measuring these
// simple contours, whose edges never retrace in the same direction.
pub(crate) fn geometry(path: &Path) -> (Bounds<Pixels>, Vec<PathCurve>) {
    let mask = ContentMask {
        bounds: Bounds::from_corners(point(px(-1024.), px(-1024.)), point(px(1024.), px(1024.))),
    };
    let path = PaintedPath::new(path.clone(), 1.0, mask, gpui::black().into());
    let (mut paints, mut curves, mut tiles) = (Vec::new(), Vec::new(), Vec::new());
    path.append_to(&mut paints, &mut curves, &mut tiles);
    let mut unique = Vec::new();
    for curve in curves {
        if !unique.contains(&curve) {
            unique.push(curve);
        }
    }
    (paints[0].bounds.map(|value| px(value.0)), unique)
}
