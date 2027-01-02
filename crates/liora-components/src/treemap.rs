//! Treemap module.
//!
//! This public module implements a proportional-area squarified treemap chart
//! for visualizing hierarchical or categorical resource distribution (such as
//! disk usage, memory breakdown, or bundle composition).
//!
//! ## Usage model
//!
//! Construct `Treemap::new(items)` inline inside any GPUI `Render` method,
//! optionally attach [`Treemap::on_select`] for interactive drill-down, and
//! render directly as an element.
//!
//! ## Design contract
//!
//! Tiles use a pure-Rust squarified layout algorithm to minimize elongated
//! slivers, pair translucent accent tints with theme foreground tokens for both
//! light and dark legibility, and hide labels gracefully on compact tiles.

use gpui::{
    App, Hsla, IntoElement, MouseButton, Pixels, RenderOnce, SharedString, Window, div, prelude::*,
    px,
};
use liora_core::{Config, unique_id};
use std::rc::Rc;

#[derive(Clone, Debug)]
/// Single weighted entry displayed as a proportional tile inside [`Treemap`].
///
/// Non-positive or non-finite values are skipped during layout so remaining
/// tiles always sum to a valid total area.
pub struct TreemapItem {
    id: SharedString,
    label: SharedString,
    value: f64,
    subtitle: Option<SharedString>,
    color: Option<Hsla>,
}

impl TreemapItem {
    /// Creates a weighted treemap entry with a stable `id`, visible `label`,
    /// and positive numeric `value`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            subtitle: None,
            color: None,
        }
    }

    /// Sets an optional secondary caption shown beneath the tile label when
    /// space permits (for example `"12.4 GB"`).
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Overrides the tile accent color instead of using the default palette.
    ///
    /// Both border and translucent fill derive from this accent color.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Returns the stable item identifier passed to selection callbacks.
    ///
    /// Preserved across descending layout sorting.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// Returns the display label of this item.
    ///
    /// Rendered on tiles with sufficient width and height.
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// Returns the raw numeric weight of this item.
    ///
    /// Values `<= 0.0` or non-finite are excluded from layout.
    pub fn value(&self) -> f64 {
        self.value
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
/// Computed rectangle for one [`TreemapItem`] inside a `[0..width] × [0..height]` box.
///
/// Coordinates are expressed in logical pixels relative to the treemap origin.
pub struct TreemapTile {
    /// Original index of the item in the caller's slice.
    pub index: usize,
    /// Left offset in logical pixels.
    pub x: f32,
    /// Top offset in logical pixels.
    pub y: f32,
    /// Tile width in logical pixels.
    pub width: f32,
    /// Tile height in logical pixels.
    pub height: f32,
    /// Normalized share of total positive weight in `(0.0, 1.0]`.
    pub share: f64,
}

/// Computes a squarified treemap layout packing positive `values` into a
/// `width × height` container while minimizing tile aspect ratios.
///
/// Non-positive and non-finite entries are omitted. Output tiles preserve each
/// entry's original `index` and exact `share` of total positive weight.
pub fn squarify_treemap(values: &[f64], width: f32, height: f32) -> Vec<TreemapTile> {
    if width <= 0.0 || height <= 0.0 {
        return Vec::new();
    }
    let mut entries: Vec<(usize, f64)> = values
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, v)| v.is_finite() && *v > 0.0)
        .collect();
    if entries.is_empty() {
        return Vec::new();
    }
    entries.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let total: f64 = entries.iter().map(|(_, v)| *v).sum();
    if !total.is_finite() || total <= 0.0 {
        return Vec::new();
    }

    let total_area = f64::from(width) * f64::from(height);
    let scaled: Vec<(usize, f64, f64)> = entries
        .into_iter()
        .map(|(idx, v)| (idx, v / total, (v / total) * total_area))
        .collect();

    let mut out = Vec::with_capacity(scaled.len());
    let mut rx = 0.0_f64;
    let mut ry = 0.0_f64;
    let mut rw = f64::from(width);
    let mut rh = f64::from(height);
    let mut cursor = 0usize;

    while cursor < scaled.len() && rw > 0.0 && rh > 0.0 {
        let short_side = rw.min(rh);
        let mut row: Vec<(usize, f64, f64)> = vec![scaled[cursor]];
        cursor += 1;
        let mut row_area = row[0].2;

        while cursor < scaled.len() {
            let candidate = scaled[cursor];
            let current_worst = worst_aspect_ratio(&row, row_area, short_side);
            let mut next_row = row.clone();
            next_row.push(candidate);
            let next_area = row_area + candidate.2;
            let next_worst = worst_aspect_ratio(&next_row, next_area, short_side);
            if next_worst <= current_worst {
                row.push(candidate);
                row_area = next_area;
                cursor += 1;
            } else {
                break;
            }
        }

        if rw >= rh {
            // Lay out a vertical column on the left side of the remaining box.
            let col_w = (row_area / rh).min(rw);
            let mut cy = ry;
            for (idx, share, area) in row {
                let tile_h = if col_w > 0.0 {
                    (area / col_w).min(ry + rh - cy)
                } else {
                    0.0
                };
                out.push(TreemapTile {
                    index: idx,
                    x: rx as f32,
                    y: cy as f32,
                    width: col_w as f32,
                    height: tile_h.max(0.0) as f32,
                    share,
                });
                cy += tile_h;
            }
            rx += col_w;
            rw = (rw - col_w).max(0.0);
        } else {
            // Lay out a horizontal strip along the top edge of the remaining box.
            let row_h = (row_area / rw).min(rh);
            let mut cx = rx;
            for (idx, share, area) in row {
                let tile_w = if row_h > 0.0 {
                    (area / row_h).min(rx + rw - cx)
                } else {
                    0.0
                };
                out.push(TreemapTile {
                    index: idx,
                    x: cx as f32,
                    y: ry as f32,
                    width: tile_w.max(0.0) as f32,
                    height: row_h as f32,
                    share,
                });
                cx += tile_w;
            }
            ry += row_h;
            rh = (rh - row_h).max(0.0);
        }
    }

    out
}

fn worst_aspect_ratio(row: &[(usize, f64, f64)], row_area: f64, side: f64) -> f64 {
    if row.is_empty() || row_area <= 0.0 || side <= 0.0 {
        return f64::INFINITY;
    }
    let side_sq = side * side;
    let area_sq = row_area * row_area;
    let mut worst = 0.0_f64;
    for &(_, _, area) in row {
        if area <= 0.0 {
            continue;
        }
        let r1 = (side_sq * area) / area_sq;
        let r2 = area_sq / (side_sq * area);
        worst = worst.max(r1.max(r2));
    }
    worst
}

/// Squarified proportional-area treemap visualization component.
///
/// Packs weighted [`TreemapItem`] entries into rounded translucent tiles with
/// adaptive typography, hover highlights, and optional click selection.
#[derive(IntoElement)]
pub struct Treemap {
    id: SharedString,
    items: Vec<TreemapItem>,
    width: Pixels,
    height: Pixels,
    gap: Pixels,
    radius: Pixels,
    show_percentage: bool,
    on_select: Option<Rc<dyn Fn(usize, &SharedString, &mut Window, &mut App) + 'static>>,
}

impl Treemap {
    /// Creates a `Treemap` from an iterator of weighted [`TreemapItem`] entries.
    ///
    /// Defaults to a `560×240px` layout with `4px` inter-tile gap and percentage captions.
    pub fn new(items: impl IntoIterator<Item = TreemapItem>) -> Self {
        Self {
            id: unique_id("treemap"),
            items: items.into_iter().collect(),
            width: px(560.0),
            height: px(240.0),
            gap: px(4.0),
            radius: px(8.0),
            show_percentage: true,
            on_select: None,
        }
    }

    /// Assigns a stable element ID for GPUI state isolation and testing.
    ///
    /// Provide unique IDs when rendering multiple treemaps in one view.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the treemap layout width in logical pixels.
    ///
    /// Defaults to `560px`.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// Sets the treemap layout height in logical pixels.
    ///
    /// Defaults to `240px`.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    /// Sets the visual spacing gap between adjacent tiles in logical pixels.
    ///
    /// Defaults to `4px`.
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = gap;
        self
    }

    /// Sets the corner radius applied to each tile in logical pixels.
    ///
    /// Defaults to `8px`.
    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }

    /// Toggles automatic percentage display alongside or in place of subtitles.
    ///
    /// Enabled by default.
    pub fn show_percentage(mut self, show: bool) -> Self {
        self.show_percentage = show;
        self
    }

    /// Registers a click callback receiving `(original_index, item_id)` when a
    /// user activates a tile with the primary mouse button.
    pub fn on_select(
        mut self,
        callback: impl Fn(usize, &SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }
}

fn palette_accent(index: usize, theme: &liora_theme::Theme) -> Hsla {
    match index % 6 {
        0 => theme.info.base,
        1 => theme.primary.base,
        2 => theme.warning.base,
        3 => theme.danger.base,
        4 => gpui::rgb(0x8b5cf6).into(),
        _ => gpui::rgb(0x06b6d4).into(),
    }
}

impl RenderOnce for Treemap {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let w = f32::from(self.width).max(1.0);
        let h = f32::from(self.height).max(1.0);
        let gap = f32::from(self.gap).max(0.0);
        let values: Vec<f64> = self.items.iter().map(|i| i.value).collect();
        let tiles = squarify_treemap(&values, w, h);
        let fill_alpha = if theme.is_dark() { 0.22 } else { 0.16 };
        let hover_alpha = if theme.is_dark() { 0.34 } else { 0.26 };

        let mut container = div()
            .id(self.id.clone())
            .relative()
            .w(self.width)
            .h(self.height)
            .rounded(px(theme.radius.lg))
            .bg(theme.neutral.card)
            .border_1()
            .border_color(theme.neutral.border)
            .overflow_hidden();

        for tile in tiles {
            let Some(item) = self.items.get(tile.index) else {
                continue;
            };
            let accent = item
                .color
                .unwrap_or_else(|| palette_accent(tile.index, &theme));
            let inset = gap * 0.5;
            let tw = (tile.width - gap).max(2.0);
            let th = (tile.height - gap).max(2.0);
            let show_label = tw >= 54.0 && th >= 26.0;
            let show_detail = tw >= 72.0 && th >= 46.0;
            let detail_text = match (&item.subtitle, self.show_percentage) {
                (Some(sub), true) => Some(format!("{} · {:.1}%", sub, tile.share * 100.0)),
                (Some(sub), false) => Some(sub.to_string()),
                (None, true) => Some(format!("{:.1}%", tile.share * 100.0)),
                (None, false) => None,
            };

            let mut tile_el = div()
                .id((self.id.clone(), tile.index))
                .absolute()
                .left(px(tile.x + inset))
                .top(px(tile.y + inset))
                .w(px(tw))
                .h(px(th))
                .rounded(self.radius)
                .border_1()
                .border_color(accent.opacity(0.45))
                .bg(accent.opacity(fill_alpha))
                .p_2()
                .overflow_hidden()
                .flex()
                .flex_col()
                .justify_between()
                .hover(move |s| s.bg(accent.opacity(hover_alpha)).border_color(accent));

            if let Some(on_select) = self.on_select.clone() {
                let idx = tile.index;
                let item_id = item.id.clone();
                tile_el = tile_el.cursor_pointer().on_click(move |event, window, cx| {
                    if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                    {
                        on_select(idx, &item_id, window, cx);
                    }
                });
            }

            if show_label {
                tile_el = tile_el.child(
                    div()
                        .text_size(px(theme.font_size.sm))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.neutral.text_1)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(item.label.clone()),
                );
            }
            if show_detail {
                if let Some(detail) = detail_text {
                    tile_el = tile_el.child(
                        div()
                            .text_size(px(theme.font_size.xs))
                            .text_color(theme.neutral.text_2)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(detail),
                    );
                }
            }

            container = container.child(tile_el);
        }

        container
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::VisualTestContext;

    #[test]
    fn squarify_treemap_conserves_area_and_filters_invalid_weights() {
        let tiles = squarify_treemap(&[40.0, 25.0, 0.0, -5.0, f64::NAN, 20.0, 15.0], 400.0, 200.0);
        assert_eq!(tiles.len(), 4);
        let total_area: f32 = tiles.iter().map(|t| t.width * t.height).sum();
        assert!((total_area - 80_000.0).abs() < 1.0);
        let total_share: f64 = tiles.iter().map(|t| t.share).sum();
        assert!((total_share - 1.0).abs() < 1e-6);
        assert_eq!(tiles[0].index, 0);
    }

    #[test]
    fn treemap_renders_cleanly_in_light_and_dark_themes() {
        struct Surface;
        impl gpui::Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Treemap::new([
                    TreemapItem::new("cargo", "target/", 42.0).subtitle("42.0 GB"),
                    TreemapItem::new("models", "models/", 28.0).subtitle("28.0 GB"),
                    TreemapItem::new("media", "media/", 18.0).subtitle("18.0 GB"),
                    TreemapItem::new("cache", "cache/", 12.0).subtitle("12.0 GB"),
                ])
                .id("test-treemap")
            }
        }

        for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
            let mut app = gpui::TestAppContext::single();
            app.update(|cx| liora_core::init_liora(cx, theme.clone()));
            let handle = app.add_window(|_, _| Surface);
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            window.update(|window, cx| {
                window.draw(cx);
                assert!(!window.painted_quads().is_empty());
            });
            app.quit();
        }
    }
}
