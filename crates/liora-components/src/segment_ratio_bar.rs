//! Segment Ratio Bar module.
//!
//! This public module implements the Liora segmented ratio bar for proportional category visualization. It keeps the reusable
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

use crate::Text;
use gpui::{
    App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, ViewElement as Component, Window,
    div, prelude::*, px,
};
use liora_core::Config;

#[derive(Clone, Debug)]
/// Data model used by segment ratio item rendering.
pub struct SegmentRatioItem {
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Machine-readable value represented by this item.
    pub value: f64,
    /// Color token or explicit color applied to the visual element.
    pub color: Hsla,
    /// Pattern used to format segment labels.
    pub label_pattern: Option<SharedString>,
    /// Pattern used to format segment values.
    pub value_pattern: Option<SharedString>,
}
impl SegmentRatioItem {
    /// Creates `SegmentRatioItem` initialized from the supplied label, value, and color.
    pub fn new(label: impl Into<SharedString>, value: f64, color: Hsla) -> Self {
        Self {
            label: label.into(),
            value,
            color,
            label_pattern: None,
            value_pattern: None,
        }
    }
    /// Sets the label pattern value used by the component.
    pub fn label_pattern(mut self, pattern: impl Into<SharedString>) -> Self {
        self.label_pattern = Some(pattern.into());
        self
    }
    /// Sets the value pattern value used by the component.
    pub fn value_pattern(mut self, pattern: impl Into<SharedString>) -> Self {
        self.value_pattern = Some(pattern.into());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control segment legend position behavior.
pub enum SegmentLegendPosition {
    /// Places the overlay above the anchor.
    Top,
    #[default]
    /// Places the overlay below the anchor.
    Bottom,
    /// Shows segment legends above and below the bar.
    Both,
    /// Hides segment legends.
    Hidden,
}

#[derive(Clone)]
/// Fluent native GPUI component for rendering Liora segment ratio bar.
pub struct SegmentRatioBar {
    items: Vec<SegmentRatioItem>,
    height: Pixels,
    radius: Pixels,
    segment_radius: Pixels,
    legend_position: SegmentLegendPosition,
    percentage_decimals: usize,
    split_legend: bool,
    legend_inset_x: Pixels,
}

impl SegmentRatioBar {
    /// Creates `SegmentRatioBar` that renders the supplied items collection.
    pub fn new(items: impl IntoIterator<Item = SegmentRatioItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
            height: px(12.0),
            radius: px(6.0),
            segment_radius: px(0.0),
            legend_position: SegmentLegendPosition::Bottom,
            percentage_decimals: 0,
            split_legend: true,
            legend_inset_x: px(6.0),
        }
    }
    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into().max(px(4.0));
        self
    }
    /// Sets the corner radius used by the rendered frame.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = radius.into().max(px(0.0));
        self
    }

    /// Sets the segment radius value used by the component.
    pub fn segment_radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.segment_radius = radius.into().max(px(0.0));
        self
    }

    /// Sets the rounded segments value used by the component.
    pub fn rounded_segments(self, radius: impl Into<Pixels>) -> Self {
        self.segment_radius(radius)
    }

    /// Sets the legend position value used by the component.
    pub fn legend_position(mut self, position: SegmentLegendPosition) -> Self {
        self.legend_position = position;
        self
    }
    /// Sets the legend top value used by the component.
    pub fn legend_top(self) -> Self {
        self.legend_position(SegmentLegendPosition::Top)
    }
    /// Sets the legend bottom value used by the component.
    pub fn legend_bottom(self) -> Self {
        self.legend_position(SegmentLegendPosition::Bottom)
    }
    /// Sets the legend both value used by the component.
    pub fn legend_both(self) -> Self {
        self.legend_position(SegmentLegendPosition::Both)
    }
    /// Configures whether legend is hidden in the rendered component.
    pub fn hide_legend(self) -> Self {
        self.legend_position(SegmentLegendPosition::Hidden)
    }
    /// Sets the number of fractional digits used for percentage labels.
    pub fn percentage_decimals(mut self, decimals: usize) -> Self {
        self.percentage_decimals = decimals.min(4);
        self
    }
    /// Sets the split legend value used by the component.
    pub fn split_legend(mut self, split: bool) -> Self {
        self.split_legend = split;
        self
    }

    /// Sets the legend inset x value used by the component.
    pub fn legend_inset_x(mut self, inset: impl Into<Pixels>) -> Self {
        self.legend_inset_x = inset.into().max(px(0.0));
        self
    }

    /// Sets the legend text inset value used by the component.
    pub fn legend_text_inset(self, inset: impl Into<Pixels>) -> Self {
        self.legend_inset_x(inset)
    }
}

impl RenderOnce for SegmentRatioBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let (scale, scaled_total) = weight_scale(&self.items);
        let legend_top = matches!(
            self.legend_position,
            SegmentLegendPosition::Top | SegmentLegendPosition::Both
        );
        let legend_bottom = matches!(
            self.legend_position,
            SegmentLegendPosition::Bottom | SegmentLegendPosition::Both
        );
        let segments: Vec<_> = self
            .items
            .iter()
            .filter_map(|item| {
                let ratio = normalized_weight(item.value, scale, scaled_total);
                (ratio > 0.).then_some((ratio, item.color))
            })
            .collect();
        let segment_radius = self.segment_radius;
        div()
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .when(legend_top, |s| {
                s.child(render_segment_legend(
                    &self.items,
                    scale,
                    scaled_total,
                    self.percentage_decimals,
                    self.split_legend,
                    self.legend_inset_x,
                ))
            })
            .child(
                div()
                    .flex()
                    .w_full()
                    .h(self.height)
                    .rounded(self.radius)
                    .overflow_hidden()
                    .bg(theme.neutral.body)
                    .child(render_segments(segments, segment_radius)),
            )
            .when(legend_bottom, |s| {
                s.child(render_segment_legend(
                    &self.items,
                    scale,
                    scaled_total,
                    self.percentage_decimals,
                    self.split_legend,
                    self.legend_inset_x,
                ))
            })
    }
}

fn render_segments(segments: Vec<(f64, Hsla)>, segment_radius: Pixels) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let scale = window.scale_factor();
            let width = (bounds.size.width.as_f32() * scale).round() as usize;
            let minimum = usize::from(width >= segments.len());
            let mut start = 0;
            let mut cumulative = 0.;
            for (index, (ratio, color)) in segments.iter().enumerate() {
                cumulative += ratio;
                let remaining = segments.len() - index - 1;
                // Share rounded device edges and reserve one pixel per positive
                // segment when possible. The final edge absorbs all roundoff.
                let end = if remaining == 0 {
                    width
                } else {
                    ((cumulative * width as f64).round() as usize)
                        .clamp(start + minimum, width - remaining * minimum)
                };
                if end > start {
                    let rect = gpui::Bounds::new(
                        bounds.origin + gpui::point(px(start as f32 / scale), px(0.)),
                        gpui::size(px((end - start) as f32 / scale), bounds.size.height),
                    );
                    let radius = segment_radius.min(rect.size.width.min(rect.size.height) / 2.);
                    window.paint_quad(gpui::fill(rect, *color).corner_radii(radius));
                }
                start = end;
            }
        },
    )
    .size_full()
}

fn weight_scale(items: &[SegmentRatioItem]) -> (f64, f64) {
    let scale = items
        .iter()
        .map(|item| item.value)
        .filter(|value| value.is_finite() && *value > 0.0)
        .fold(0.0, f64::max);
    if scale == 0.0 {
        return (0.0, 0.0);
    }

    let scaled_total = items
        .iter()
        .map(|item| {
            if item.value.is_finite() && item.value > 0.0 {
                item.value / scale
            } else {
                0.0
            }
        })
        .sum::<f64>();
    (scale, scaled_total)
}

fn normalized_weight(value: f64, scale: f64, scaled_total: f64) -> f64 {
    if value.is_finite() && value > 0.0 && scale > 0.0 && scaled_total > 0.0 {
        (value / scale) / scaled_total
    } else {
        0.0
    }
}

fn render_segment_legend(
    items: &[SegmentRatioItem],
    scale: f64,
    scaled_total: f64,
    decimals: usize,
    split: bool,
    inset_x: Pixels,
) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .w_full()
        .children(items.iter().map(move |item| {
            let ratio = normalized_weight(item.value, scale, scaled_total);
            let pct = ratio * 100.0;
            let label = item
                .label_pattern
                .as_ref()
                .map(|pattern| format_segment_pattern(pattern, item, pct, decimals))
                .unwrap_or_else(|| item.label.to_string());
            let value = item
                .value_pattern
                .as_ref()
                .map(|pattern| format_segment_pattern(pattern, item, pct, decimals))
                .unwrap_or_else(|| format!("{:.*}%", decimals, pct));
            let segment_width = gpui::relative(ratio as f32);
            div()
                .flex()
                .items_center()
                .gap_2()
                .w(segment_width)
                // Let an otherwise unreadable legend wrap without widening the data bar.
                .min_w(px(88.) + inset_x * 2.)
                .flex_grow(1.)
                .px(inset_x)
                .when(split, |s| s.justify_between())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(div().w(px(8.0)).h(px(8.0)).rounded_full().bg(item.color))
                        .min_w(px(0.0))
                        .child(Text::new(label).size(px(12.0))),
                )
                .child(
                    div()
                        .flex_none()
                        .text_align(gpui::TextAlign::Right)
                        .child(Text::new(value).size(px(12.0))),
                )
        }))
}

fn format_segment_pattern(
    pattern: &str,
    item: &SegmentRatioItem,
    pct: f64,
    decimals: usize,
) -> String {
    let mut result = String::with_capacity(pattern.len());
    let mut value = None;
    let mut percent = None;
    // Only scan the original pattern; inserted labels are always literal.
    for part in pattern.split_inclusive('}') {
        if let Some(prefix) = part.strip_suffix("{label}") {
            result.push_str(prefix);
            result.push_str(&item.label);
        } else if let Some(prefix) = part.strip_suffix("{value}") {
            result.push_str(prefix);
            result.push_str(value.get_or_insert_with(|| format_value(item.value)));
        } else if let Some(prefix) = part.strip_suffix("{percent}") {
            result.push_str(prefix);
            result.push_str(percent.get_or_insert_with(|| format!("{:.*}%", decimals, pct)));
        } else {
            result.push_str(part);
        }
    }
    result
}

fn format_value(value: f64) -> String {
    if value.fract().abs() < f64::EPSILON {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

impl IntoElement for SegmentRatioBar {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_ratio_bar_patterns_preserve_inserted_label_tokens() {
        let item = SegmentRatioItem::new("预算{value}/{percent}/{label}", 42.0, gpui::blue())
            .label_pattern("标题:{label}; {value}; {percent}")
            .value_pattern("{percent}|{label}|{value}|{label}");
        assert_eq!(
            format_segment_pattern(item.label_pattern.as_ref().unwrap(), &item, 12.5, 1),
            "标题:预算{value}/{percent}/{label}; 42; 12.5%"
        );
        assert_eq!(
            format_segment_pattern(item.value_pattern.as_ref().unwrap(), &item, 12.5, 1),
            "12.5%|预算{value}/{percent}/{label}|42|预算{value}/{percent}/{label}"
        );
    }

    #[test]
    fn segment_ratio_bar_patterns_preserve_original_token_and_literal_rules() {
        let item = SegmentRatioItem::new("直连🙂", 42.4, gpui::blue());
        for (pattern, expected) in [
            ("", ""),
            ("纯文本🙂", "纯文本🙂"),
            ("{label}", "直连🙂"),
            (
                "{label}/{value}/{percent}/{value}/{percent}",
                "直连🙂/42.4/12.5%/42.4/12.5%",
            ),
            ("{{label}}|{{value}}|{{percent}}", "{直连🙂}|{42.4}|{12.5%}"),
            (
                "{unknown}|{Label}|{valueX}|{label",
                "{unknown}|{Label}|{valueX}|{label",
            ),
            (
                "{prefix{label}}|{value{percent}",
                "{prefix直连🙂}|{value12.5%",
            ),
            ("}{value}}|{percent}}}|{{label}", "}42.4}|12.5%}}|{直连🙂"),
        ] {
            assert_eq!(format_segment_pattern(pattern, &item, 12.5, 1), expected);
        }
    }

    #[test]
    fn segment_ratio_bar_tracks_legend_position() {
        let bar = SegmentRatioBar::new([SegmentRatioItem::new("Direct", 42.0, gpui::blue())])
            .legend_top()
            .percentage_decimals(2)
            .split_legend(true)
            .height(px(18.0))
            .legend_inset_x(px(10.0))
            .radius(px(12.0))
            .segment_radius(px(4.0));
        assert_eq!(bar.legend_position, SegmentLegendPosition::Top);
        assert_eq!(bar.percentage_decimals, 2);
        assert!(bar.split_legend);
        assert_eq!(bar.height, px(18.0));
        assert_eq!(bar.legend_inset_x, px(10.0));
        assert_eq!(bar.radius, px(12.0));
        assert_eq!(bar.segment_radius, px(4.0));
    }

    #[test]
    fn segment_ratio_bar_clamps_height_during_real_layout() {
        struct Page;
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    div()
                        .debug_selector(|| "segment-ratio-clamped".to_string())
                        .w(px(200.0))
                        .child(
                            SegmentRatioBar::new([
                                SegmentRatioItem::new("first", 1.0, gpui::blue()),
                                SegmentRatioItem::new("second", 3.0, gpui::red()),
                            ])
                            .hide_legend()
                            .height(px(1.0)),
                        ),
                )
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| Page);
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let bounds = window
            .debug_bounds("segment-ratio-clamped")
            .expect("the public SegmentRatioBar wrapper should be laid out");
        assert_eq!(bounds.size.width, px(200.0));
        assert_eq!(bounds.size.height, px(4.0));
        app.quit();
    }

    fn normalized_ratios(values: &[f64]) -> Vec<f64> {
        let items = values
            .iter()
            .map(|value| SegmentRatioItem::new("test", *value, gpui::blue()))
            .collect::<Vec<_>>();
        let (scale, scaled_total) = weight_scale(&items);
        items
            .iter()
            .map(|item| normalized_weight(item.value, scale, scaled_total))
            .collect()
    }

    fn assert_ratios(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
        }
    }

    #[test]
    fn segment_ratio_bar_normalizes_fractional_weights() {
        assert_ratios(&normalized_ratios(&[0.2, 0.3]), &[0.4, 0.6]);
    }

    #[test]
    fn segment_ratio_bar_normalizes_large_weights_without_overflow() {
        assert_ratios(&normalized_ratios(&[1.0e308, 1.0e308]), &[0.5, 0.5]);
    }

    #[test]
    fn segment_ratio_bar_ignores_non_finite_weights() {
        assert_ratios(
            &normalized_ratios(&[f64::NAN, 0.25, f64::INFINITY, 0.75, f64::NEG_INFINITY, -1.0]),
            &[0.0, 0.25, 0.0, 0.75, 0.0, 0.0],
        );
    }

    #[test]
    fn segment_ratio_bar_keeps_zero_and_negative_weights_empty() {
        assert_ratios(&normalized_ratios(&[0.0, 0.0]), &[0.0, 0.0]);
        assert_ratios(&normalized_ratios(&[-1.0, -2.0]), &[0.0, 0.0]);
    }

    #[gpui::test]
    fn short_segments_share_rounded_edges_and_zero_totals_paint_no_fill(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Page(bool);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let weight = if self.0 { 0. } else { 1. };
                div()
                    .debug_selector(|| "pixel-track".into())
                    .w(px(103.))
                    .child(
                        SegmentRatioBar::new([
                            SegmentRatioItem::new("A", weight, gpui::red()),
                            SegmentRatioItem::new("B", weight * 0.0001, gpui::blue()),
                            SegmentRatioItem::new("C", weight, gpui::green()),
                        ])
                        .hide_legend()
                        .radius(px(0.)),
                    )
            }
        }
        cx.update(crate::init_liora);
        for empty in [false, true] {
            let handle = cx.add_window(|_, _| Page(empty));
            let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
            for scale in [1., 1.25, 1.5, 2.] {
                window.update(|window, cx| {
                    window.set_scale_factor(scale);
                    window.refresh();
                    window.draw(cx);
                    let fills = window
                        .painted_quads()
                        .into_iter()
                        .filter(|q| {
                            [gpui::red(), gpui::blue(), gpui::green()]
                                .into_iter()
                                .any(|color| q.background.as_solid() == Some(color))
                        })
                        .collect::<Vec<_>>();
                    if empty {
                        assert!(fills.is_empty());
                    } else {
                        assert_eq!(fills.len(), 3);
                        assert_eq!(fills[1].bounds.size.width.0, 1.);
                        assert_eq!(fills[0].bounds.left().0, 0.);
                        let track = window.debug_bounds("pixel-track").unwrap().scale(scale);
                        assert_eq!(fills[2].bounds.right(), track.right());
                        assert!(
                            fills
                                .windows(2)
                                .all(|pair| pair[0].bounds.right() == pair[1].bounds.left())
                        );
                    }
                });
            }
        }
    }

    #[gpui::test]
    fn short_segment_keeps_its_swatch_in_a_wrapped_legend(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init_liora);
        struct Legend;
        impl gpui::Render for Legend {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(150.)).child(SegmentRatioBar::new([
                    SegmentRatioItem::new("A", 99., gpui::red()),
                    SegmentRatioItem::new("B", 1., gpui::blue()),
                ]))
            }
        }
        let handle = cx.add_window(|_, _| Legend);
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| window.draw(cx));
        window.update(|window, _| {
            let size = px(8.).scale(window.scale_factor());
            let swatches = window
                .painted_quads()
                .into_iter()
                .filter(|quad| quad.bounds.size.width == size && quad.bounds.size.height == size)
                .collect::<Vec<_>>();
            assert_eq!(swatches.len(), 2);
            assert_eq!(swatches[1].background.as_solid(), Some(gpui::blue()));
            assert!(swatches[1].bounds.top() >= swatches[0].bounds.bottom());
        });
    }
}
