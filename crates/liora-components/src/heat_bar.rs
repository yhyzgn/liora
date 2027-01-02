//! Heat Bar module.
//!
//! This public module implements the Liora heat bar component for compact intensity/threshold visualization. It keeps the reusable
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
    App, Background, BorderStyle, Bounds, Corners, Edges, Hsla, IntoElement, Pixels, RenderOnce,
    SharedString, ViewElement as Component, Window, div, point, prelude::*, px, quad, size,
};
use liora_core::Config;
#[cfg(test)]
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Debug)]
/// Data model used by heat bar item rendering.
pub struct HeatBarItem {
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Machine-readable value represented by this item.
    pub value: f64,
    /// Color token or explicit color applied to the visual element.
    pub color: Hsla,
}
impl HeatBarItem {
    /// Creates `HeatBarItem` initialized from the supplied label, value, and color.
    pub fn new(label: impl Into<SharedString>, value: f64, color: Hsla) -> Self {
        Self {
            label: label.into(),
            value,
            color,
        }
    }
}

#[derive(Clone, Debug)]
/// Fluent native GPUI component for rendering Liora heat bar legend.
pub struct HeatBarLegend {
    /// User-facing label rendered for this item.
    pub label: SharedString,
    /// Count displayed by this legend item.
    pub count: usize,
    /// Color token or explicit color applied to the visual element.
    pub color: Hsla,
}
impl HeatBarLegend {
    /// Creates `HeatBarLegend` initialized from the supplied label, count, and color.
    pub fn new(label: impl Into<SharedString>, count: usize, color: Hsla) -> Self {
        Self {
            label: label.into(),
            count,
            color,
        }
    }
}

#[derive(Clone, Debug)]
/// Fluent native GPUI component for rendering Liora heat bar color range.
pub struct HeatBarColorRange {
    /// Lower bound of the numeric range.
    pub min: f64,
    /// Upper bound of the numeric range.
    pub max: f64,
    /// Color token or explicit color applied to the visual element.
    pub color: Hsla,
}

impl HeatBarColorRange {
    /// Creates `HeatBarColorRange` initialized from the supplied min, max, and color.
    pub fn new(min: f64, max: f64, color: Hsla) -> Self {
        Self { min, max, color }
    }

    /// Sets the up to value used by the component.
    pub fn up_to(max: f64, color: Hsla) -> Self {
        Self::new(f64::NEG_INFINITY, max, color)
    }

    /// Sets the above value used by the component.
    pub fn above(min: f64, color: Hsla) -> Self {
        Self::new(min, f64::INFINITY, color)
    }

    fn contains(&self, value: f64) -> bool {
        value >= self.min && value <= self.max
    }
}

// For ordered, disjoint ranges (including shared endpoints), lower-bound
// lookup preserves the first inclusive match. Custom overlaps retain source order.
fn range_lookup(ranges: &[HeatBarColorRange]) -> impl Fn(f64) -> Option<Hsla> + '_ {
    let ordered = ranges.iter().all(|range| range.min <= range.max)
        && ranges.windows(2).all(|pair| pair[0].max <= pair[1].min);
    move |value| {
        if ordered {
            let index = ranges.partition_point(|range| {
                #[cfg(test)]
                tests::PROBES.with(|count| count.set(count.get() + 1));
                range.max < value
            });
            ranges.get(index).filter(|range| range.contains(value))
        } else {
            ranges.iter().find(|range| range.contains(value))
        }
        .map(|range| range.color)
    }
}

#[derive(Clone)]
/// Fluent native GPUI component for rendering Liora heat bar.
pub struct HeatBar {
    items: Vec<HeatBarItem>,
    legends: Vec<HeatBarLegend>,
    color_ranges: Vec<HeatBarColorRange>,
    height: Pixels,
    bar_width: Pixels,
    gap: Pixels,
    max_value: Option<f64>,
    show_axis: bool,
    x_labels: Vec<SharedString>,
    #[cfg(test)]
    paint_geometry: Option<Rc<Cell<Option<(Bounds<Pixels>, Bounds<Pixels>)>>>>,
}

impl HeatBar {
    /// Creates `HeatBar` that renders the supplied items collection.
    pub fn new(items: impl IntoIterator<Item = HeatBarItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
            legends: Vec::new(),
            color_ranges: Vec::new(),
            height: px(180.0),
            bar_width: px(4.0),
            gap: px(3.0),
            max_value: None,
            show_axis: true,
            x_labels: Vec::new(),
            #[cfg(test)]
            paint_geometry: None,
        }
    }
    /// Sets the legends value used by the component.
    pub fn legends(mut self, legends: impl IntoIterator<Item = HeatBarLegend>) -> Self {
        self.legends = legends.into_iter().collect();
        self
    }
    /// Sets the color ranges value used by the component.
    pub fn color_ranges(mut self, ranges: impl IntoIterator<Item = HeatBarColorRange>) -> Self {
        self.color_ranges = ranges.into_iter().collect();
        self
    }
    /// Sets the component height token used during GPUI layout.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into().max(px(60.0));
        self
    }
    /// Sets a fixed bar width instead of automatic band sizing.
    pub fn bar_width(mut self, width: impl Into<Pixels>) -> Self {
        self.bar_width = width.into().max(px(1.0));
        self
    }
    /// Sets the spacing between child elements.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into().max(px(0.0));
        self
    }
    /// Sets the maximum value limit.
    pub fn max_value(mut self, value: f64) -> Self {
        self.max_value = value.is_finite().then_some(value.max(1.0));
        self
    }
    /// Configures whether axis is visible in the rendered component.
    pub fn show_axis(mut self, show: bool) -> Self {
        self.show_axis = show;
        self
    }
    /// Sets the x labels value used by the component.
    pub fn x_labels(mut self, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.x_labels = labels.into_iter().map(Into::into).collect();
        self
    }

    fn resolved_max_value(&self) -> f64 {
        self.max_value.unwrap_or_else(|| {
            self.items
                .iter()
                .map(|item| item.value)
                .filter(|value| value.is_finite())
                .fold(0.0_f64, f64::max)
                .max(1.0)
        })
    }
}

impl RenderOnce for HeatBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        let chart_width = self.bar_width * self.items.len() as f32
            + self.gap * self.items.len().saturating_sub(1) as f32
            + if self.show_axis { px(36.0) } else { px(0.0) };
        let max = self.resolved_max_value();
        let items = self.items;
        let bar_width = self.bar_width;
        let gap = self.gap;
        let color_ranges = self.color_ranges;
        let show_axis = self.show_axis;
        let left_pad = if show_axis { px(30.0) } else { px(0.0) };
        #[cfg(test)]
        let paint_geometry = self.paint_geometry;
        let axis_color = theme.neutral.text_3;
        let grid = theme.neutral.divider.opacity(0.55);
        div()
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .when(!self.legends.is_empty(), |s| {
                s.child(
                    div()
                        .flex()
                        .gap_4()
                        .children(self.legends.into_iter().map(|legend| {
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(div().w(px(8.0)).h(px(8.0)).rounded_full().bg(legend.color))
                                .child(
                                    Text::new(format!("{} {}", legend.label, legend.count))
                                        .size(px(12.0)),
                                )
                        })),
                )
            })
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let top = bounds.top() + px(8.0);
                        let bottom = bounds.bottom() - px(22.0);
                        let plot_h = (bottom - top).max(px(1.0));
                        if show_axis {
                            for tick in [0.0, 0.5, 1.0] {
                                let y = bottom - plot_h * tick;
                                window.paint_quad(gpui::fill(
                                    Bounds::new(
                                        point(bounds.left() + left_pad, y),
                                        size(bounds.size.width - left_pad, px(1.0)),
                                    ),
                                    Background::from(grid),
                                ));
                            }
                        }
                        let color_for = range_lookup(&color_ranges);
                        for (index, item) in items.iter().enumerate() {
                            if !item.value.is_finite() {
                                continue;
                            }
                            let h = (plot_h.as_f32() * (item.value / max).clamp(0.0, 1.0) as f32)
                                .max(1.0);
                            let x = bounds.left() + left_pad + (bar_width + gap) * index as f32;
                            let rect =
                                Bounds::new(point(x, bottom - px(h)), size(bar_width, px(h)));
                            #[cfg(test)]
                            if index == 0 {
                                if let Some(paint_geometry) = &paint_geometry {
                                    paint_geometry.set(Some((bounds, rect)));
                                }
                            }
                            let color = color_for(item.value).unwrap_or(item.color);
                            window.paint_quad(quad(
                                rect,
                                Corners::all(bar_width / 2.0).clamp_radii_for_quad_size(rect.size),
                                Background::from(color),
                                Edges::all(px(0.0)),
                                gpui::transparent_black(),
                                BorderStyle::Solid,
                            ));
                        }
                    },
                )
                .w(chart_width)
                .h(self.height),
            )
            .when(!self.x_labels.is_empty(), |s| {
                let labels = div()
                    .ml(left_pad)
                    .w(chart_width - left_pad)
                    .flex()
                    .justify_between()
                    .text_color(axis_color)
                    .text_size(px(11.0))
                    .children(self.x_labels.into_iter().map(|l| div().child(l)));
                #[cfg(test)]
                let labels = labels.debug_selector(|| "heat-bar-x-labels".to_string());
                s.child(labels)
            })
    }
}

impl IntoElement for HeatBar {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heat_bar_tracks_visual_options() {
        let heat = HeatBar::new([HeatBarItem::new("10:00", 3.0, gpui::red())])
            .max_value(10.0)
            .height(px(120.0))
            .bar_width(px(5.0))
            .gap(px(2.0))
            .show_axis(false)
            .color_ranges([HeatBarColorRange::new(0.0, 5.0, gpui::blue())]);
        assert_eq!(heat.max_value, Some(10.0));
        assert_eq!(heat.height, px(120.0));
        assert_eq!(heat.bar_width, px(5.0));
        assert_eq!(heat.gap, px(2.0));
        assert!(!heat.show_axis);
        assert_eq!(heat.color_ranges.len(), 1);
    }

    #[test]
    fn heat_bar_auto_domain_ignores_non_finite_items() {
        let finite =
            HeatBar::new([5.0, 10.0].map(|value| HeatBarItem::new("finite", value, gpui::red())));
        let mixed = HeatBar::new(
            [5.0, 10.0, f64::INFINITY, f64::NAN]
                .map(|value| HeatBarItem::new("mixed", value, gpui::red())),
        );

        assert_eq!(finite.resolved_max_value(), 10.0);
        assert_eq!(mixed.resolved_max_value(), finite.resolved_max_value());
    }

    #[test]
    fn heat_bar_domain_preserves_floor_and_explicit_limits() {
        for values in [
            vec![],
            vec![f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
            vec![-5.0, 0.0, 0.5],
        ] {
            let heat = HeatBar::new(
                values
                    .into_iter()
                    .map(|value| HeatBarItem::new("floor", value, gpui::red())),
            );
            assert_eq!(heat.resolved_max_value(), 1.0);
        }

        let heat = HeatBar::new(
            [5.0, 10.0, f64::INFINITY, f64::NAN]
                .map(|value| HeatBarItem::new("explicit", value, gpui::red())),
        );
        assert_eq!(heat.clone().max_value(20.0).resolved_max_value(), 20.0);
        assert_eq!(heat.clone().max_value(0.5).resolved_max_value(), 1.0);
        assert_eq!(heat.clone().max_value(-5.0).resolved_max_value(), 1.0);
        for invalid in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert_eq!(heat.clone().max_value(invalid).max_value, None);
        }
    }

    #[test]
    fn heat_bar_color_ranges_match_inclusive_bounds() {
        let range = HeatBarColorRange::new(3.0, 7.0, gpui::yellow());
        assert!(!range.contains(2.9));
        assert!(range.contains(3.0));
        assert!(range.contains(7.0));
        assert!(!range.contains(7.1));
    }

    #[test]
    fn rendered_bar_heights_ignore_non_finite_values_and_respect_explicit_maximum()
    -> Result<(), Box<dyn std::error::Error>> {
        use gpui::{Point, TestAppContext};

        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let mut window = app.add_empty_window();
        let [full, half, quarter] = [(40.0, None), (20.0, None), (20.0, Some(80.0))].map(
            |(value, maximum)| -> Result<_, Box<dyn std::error::Error>> {
                let paint_geometry = Rc::new(Cell::new(None));
                let mut heat = HeatBar::new(
                    [value, 40.0, f64::INFINITY, f64::NAN]
                        .map(|value| HeatBarItem::new("Sample", value, gpui::red())),
                )
                .height(px(110.0))
                .bar_width(px(6.0))
                .gap(px(2.0))
                .show_axis(false);
                if let Some(maximum) = maximum {
                    heat = heat.max_value(maximum);
                }
                heat.paint_geometry = Some(paint_geometry.clone());
                window.draw(Point::default(), size(px(320.0), px(160.0)), |_, _| {
                    div().w(px(320.0)).child(heat).into_element()
                });
                let (canvas, bar) = paint_geometry
                    .get()
                    .ok_or("Canvas and first bar must be painted")?;
                assert_eq!(canvas.size.height, px(110.0));
                assert_eq!(bar.size.width, px(6.0));
                Ok(bar)
            },
        );
        let [full, half, quarter] = [full?, half?, quarter?];

        assert!(full.size.height > px(0.0));
        assert_eq!(half.size.height * 2.0, full.size.height);
        assert_eq!(quarter.size.height * 4.0, full.size.height);
        assert_eq!(half.bottom(), full.bottom());
        assert_eq!(quarter.bottom(), full.bottom());
        app.quit();
        Ok(())
    }

    struct HeatBarLayoutTest {
        show_axis: bool,
        paint_geometry: Rc<Cell<Option<(Bounds<Pixels>, Bounds<Pixels>)>>>,
    }

    impl gpui::Render for HeatBarLayoutTest {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let mut heat = HeatBar::new(
                (0..48).map(|index| HeatBarItem::new(format!("t{index}"), 5.0, gpui::blue())),
            )
            .bar_width(px(4.0))
            .gap(px(3.0))
            .show_axis(self.show_axis)
            .x_labels(["00:00", "12:00", "24:00"]);
            heat.paint_geometry = Some(self.paint_geometry.clone());
            div()
                .w(px(600.0))
                .debug_selector(|| "heat-bar-wide-parent".to_string())
                .child(heat)
        }
    }

    #[gpui::test]
    fn heat_bar_x_labels_align_with_canvas_in_wide_parent(cx: &mut gpui::TestAppContext) {
        let result = heat_bar_x_labels_align_with_canvas_in_wide_parent_inner(cx);
        assert!(
            result.is_ok(),
            "heat bar label layout test failed: {result:?}"
        );
    }

    fn heat_bar_x_labels_align_with_canvas_in_wide_parent_inner(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), Box<dyn std::error::Error>> {
        cx.update(crate::init_liora);
        for show_axis in [true, false] {
            let paint_geometry = Rc::new(Cell::new(None));
            let handle = cx.add_window(|_, _| HeatBarLayoutTest {
                show_axis,
                paint_geometry: paint_geometry.clone(),
            });
            let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
            window.update(|window, cx| window.draw(cx));
            let (canvas, first_bar) = paint_geometry
                .get()
                .ok_or("Canvas and first bar were not painted")?;
            let labels = window
                .debug_bounds("heat-bar-x-labels")
                .ok_or("heat bar x-label bounds are missing")?;
            let parent = window
                .debug_bounds("heat-bar-wide-parent")
                .ok_or("heat bar parent bounds are missing")?;
            assert_eq!(parent.size.width, px(600.0));
            assert!(canvas.right() < parent.right());
            assert_eq!(labels.right(), canvas.right(), "show_axis={show_axis}");
            assert_eq!(labels.left(), first_bar.left(), "show_axis={show_axis}");
        }
        Ok(())
    }

    thread_local! {
        pub(super) static PROBES: Cell<usize> = const { Cell::new(0) };
    }

    #[test]
    fn ordered_heat_ranges_keep_first_inclusive_match_with_bounded_lookup() {
        let ranges = (0..1024)
            .map(|i| {
                HeatBarColorRange::new(
                    i as f64,
                    (i + 1) as f64,
                    if i % 2 == 0 {
                        gpui::blue()
                    } else {
                        gpui::red()
                    },
                )
            })
            .collect::<Vec<_>>();
        let lookup = range_lookup(&ranges);
        for value in [-1., 0., 1., 1.0001, 512., 1024., 1025.] {
            PROBES.set(0);
            assert_eq!(
                lookup(value),
                ranges
                    .iter()
                    .find(|range| range.contains(value))
                    .map(|range| range.color)
            );
            assert!((1..=11).contains(&PROBES.get()));
        }
        // Gaps use the item color, and caller order wins for overlapping ranges.
        let gap = [
            HeatBarColorRange::up_to(3., gpui::blue()),
            HeatBarColorRange::above(7., gpui::red()),
        ];
        assert_eq!(range_lookup(&gap)(5.), None);
        let custom = [
            HeatBarColorRange::above(5., gpui::red()),
            HeatBarColorRange::up_to(7., gpui::blue()),
        ];
        assert_eq!(range_lookup(&custom)(6.), Some(gpui::red()));
        assert_eq!(range_lookup(&custom)(4.), Some(gpui::blue()));
    }
}
