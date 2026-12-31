//! Inspect logical fills across GPUI's renderer optimizations.
//! A rounded background can consist of a flat interior and several edge strips.

use gpui::{Quad, Window};

pub(super) fn painted_fills(window: &Window) -> Vec<Quad> {
    let mut fills: Vec<Quad> = Vec::new();
    let mut covered = 0.0;
    for mut quad in window.painted_quads() {
        let visible = quad.bounds.intersect(&quad.content_mask.bounds);
        // Split quads retain their outer bounds and background. Combine only
        // adjacent pieces of one fill and keep the shaped strip's corner radii.
        if let Some(fill) = fills.last_mut()
            && fill.bounds == quad.bounds
            && fill.background == quad.background
            && covered < fill.bounds.size.width.0 * fill.bounds.size.height.0
            && visible != quad.bounds
        {
            quad.content_mask.bounds = fill.content_mask.bounds.union(&visible);
            *fill = quad;
        } else {
            quad.content_mask.bounds = visible;
            fills.push(quad);
            covered = 0.0;
        }
        covered += visible.size.width.0 * visible.size.height.0;
    }
    fills
}
