//! Chart Frame module.
//!
//! This crate-internal module implements the Liora internal chart frame renderer shared by chart components. It keeps the reusable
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

use crate::chart::{ChartAxisLabel, ChartOptions, ChartPalette, default_y_format};
use crate::chart_scale::{ScaleLinear, ScalePoint};
use gpui::{
    App, Background, Hsla, Pixels, SharedString, TextAlign, TextRun, Window, fill, point, px, size,
};
use liora_core::{ui_font_family, ui_font_weight};

// Label ink occupies a 14px line. Bound generation before allocating ticks,
// then remove coincident positions caused by flat or subnormal domains.
fn frame_ticks(y: &ScaleLinear, requested: usize, height: f32) -> Vec<(f64, f32)> {
    const LINE_HEIGHT: f32 = 14.0;
    if !height.is_finite() || height <= 0.0 {
        return Vec::new();
    }
    let slots = (height / LINE_HEIGHT).min(4095.) as usize + 1;
    let mut ticks = y.ticks(requested.min(slots));
    ticks.dedup_by(|a, b| (a.1 - b.1).abs() < LINE_HEIGHT);
    ticks
}

/// Geometry and scale parameters required to paint Cartesian chart gridlines and axes.
///
/// Grouping these fields keeps `paint_chart_frame` readable without clippy argument suppressions.
pub struct ChartFrameParams<'a> {
    pub left: Pixels,
    pub top: Pixels,
    pub width: Pixels,
    pub height: Pixels,
    pub labels: &'a [ChartAxisLabel],
    pub x: &'a ScalePoint,
    pub y: &'a ScaleLinear,
    pub palette: &'a ChartPalette,
    pub options: &'a ChartOptions,
}

pub fn paint_chart_frame(params: &ChartFrameParams<'_>, window: &mut Window, cx: &mut App) {
    let ChartFrameParams {
        left,
        top,
        width,
        height,
        labels,
        x,
        y,
        palette,
        options,
    } = *params;
    let y_format = options.y_format.unwrap_or(default_y_format);
    for (value, y_pos) in frame_ticks(y, options.y_tick_count, height.as_f32()) {
        let y_abs = top + px(y_pos);
        if options.show_grid {
            window.paint_quad(fill(
                gpui::Bounds::new(point(left, y_abs), size(width, px(1.0))),
                Background::from(palette.grid),
            ));
        }
        if options.show_axis {
            // Measure and right-align tick labels inside the left gutter so wide
            // scientific or negative labels do not collide with the y-axis line.
            let line = shape_chart_label(y_format(value), palette.label, window, cx);
            let gutter_left = left - options.padding.left;
            let x_pos = (left - line.width - px(6.0)).max(gutter_left);
            let _ = line.paint(
                point(x_pos, y_abs - px(7.0)),
                px(14.0),
                TextAlign::Left,
                None,
                window,
                cx,
            );
        }
    }

    if options.show_axis {
        window.paint_quad(fill(
            gpui::Bounds::new(point(left, top + height), size(width, px(1.0))),
            Background::from(palette.axis),
        ));
        window.paint_quad(fill(
            gpui::Bounds::new(point(left, top), size(px(1.0), height)),
            Background::from(palette.axis),
        ));

        // Use the actual shaped width, including fallback fonts. Keep edge labels
        // in the padded canvas and skip later labels that would overpaint them.
        let mut next_left = px(0.);
        let available = width + options.padding.left + options.padding.right;
        for label in labels {
            if let Some(x_pos) = x.tick_index(label.index) {
                let line = shape_chart_label(label.label.clone(), palette.label, window, cx);
                let Some(start) = label_start(
                    px(x_pos) + options.padding.left,
                    line.width,
                    available,
                    next_left,
                ) else {
                    continue;
                };
                let origin = point(left - options.padding.left + start, top + height + px(8.));
                let _ = line.paint(origin, px(14.), TextAlign::Left, None, window, cx);
                next_left = start + line.width + px(4.);
            }
        }
    }
}

fn label_start(
    center: Pixels,
    width: Pixels,
    available: Pixels,
    next_left: Pixels,
) -> Option<Pixels> {
    if width > available {
        return None;
    }
    let start = (center - width * 0.5).clamp(px(0.), available - width);
    (start >= next_left).then_some(start)
}

pub fn paint_chart_label_aligned(
    text: SharedString,
    origin: gpui::Point<Pixels>,
    color: Hsla,
    _align: TextAlign,
    _align_width: Option<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let line = shape_chart_label(text, color, window, cx);
    let _ = line.paint(origin, px(14.0), gpui::TextAlign::Left, None, window, cx);
}

// Share shaping between measured axis labels and the other chart annotations.
fn shape_chart_label(
    text: SharedString,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> gpui::ShapedLine {
    let mut style = window.text_style();
    if let Some(family) = ui_font_family(cx) {
        style.font_family = family;
    }
    if let Some(weight) = ui_font_weight(cx) {
        style.font_weight = weight;
    }
    let run = TextRun {
        len: text.len(),
        font: style.font(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text, px(11.0), &[run], None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_labels_respect_the_canvas_edges_and_previous_text() {
        // Labels may be wider than a category, especially with CJK fallback fonts.
        assert_eq!(label_start(px(5.), px(40.), px(100.), px(0.)), Some(px(0.)));
        assert_eq!(label_start(px(50.), px(40.), px(100.), px(44.)), None);
        assert_eq!(
            label_start(px(95.), px(40.), px(100.), px(44.)),
            Some(px(60.))
        );
        assert_eq!(label_start(px(50.), px(120.), px(100.), px(0.)), None);
    }

    #[test]
    fn frame_limits_tick_work_before_allocating_and_skips_coincident_labels() {
        let scale = ScaleLinear::new((-10., 10.), (140., 0.));
        // Frame density is a display policy. Explicit public tick counts stay intact.
        assert_eq!(scale.ticks(1000).len(), 1000);
        let ticks = frame_ticks(&scale, usize::MAX, 140.);
        assert_eq!(ticks.len(), 11);
        assert_eq!(ticks.first(), Some(&(-10., 140.)));
        assert_eq!(ticks.last(), Some(&(10., 0.)));
        assert_eq!(
            frame_ticks(&ScaleLinear::new((7., 7.), (140., 0.)), 1000, 140.).len(),
            1
        );
        assert_eq!(
            frame_ticks(
                &ScaleLinear::new((0., f64::from_bits(1)), (140., 0.)),
                1000,
                140.
            )
            .len(),
            2
        );
        assert!(frame_ticks(&scale, 1000, 0.).is_empty());
    }
}
