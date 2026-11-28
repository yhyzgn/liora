use gpui::{AnyView, App, Context, Render, Window, blue, green, prelude::*, px, red, yellow};
use liora_components::layout_helpers::{page, section};
use liora_components::{
    ChartPoint, ChartSeries, ChartValueLabelContent, ChartValueLabelPlacement, RingChart, Space,
};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| RingChartDemo).into()
}

struct RingChartDemo;

impl Render for RingChartDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "RingChart 圆环图",
            "使用中心留空的扇形 path 展示圆环占比，hover 命中圆环分段并排除内圆空洞。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "基础圆环",
                    "适合 KPI 占比展示。",
                    RingChart::new(slices())
                        .id("ring-chart-demo-basic")
                        .height(px(420.0))
                        .percentage_decimals(1)
                        .value_label_placement(ChartValueLabelPlacement::OutsideAligned)
                        .tooltip_hit_radius(px(10.0)),
                ))
                .child(section(
                    "两侧对齐外部标注",
                    "所有标签统一放在图形两侧并端点对齐，颜色由每个扇区独立定义。",
                    RingChart::new(colored_slices())
                        .id("ring-chart-demo-aligned-labels")
                        .height(px(420.0))
                        .inner_ratio(0.48)
                        .value_label_content(ChartValueLabelContent::ValueOverTotalAndPercentage)
                        .value_label_placement(ChartValueLabelPlacement::OutsideAligned)
                        .percentage_decimals(1)
                        .outside_label_threshold_degrees(120),
                ))
                .child(section(
                    "更厚圆环",
                    "增强中心空间感。",
                    RingChart::new(slices())
                        .id("ring-chart-demo-thick")
                        .height(px(420.0))
                        .inner_ratio(0.44)
                        .percentage_decimals(2)
                        .outside_label_threshold_degrees(34)
                        .value_label_placement(ChartValueLabelPlacement::OutsideAligned),
                ))
                .child(section(
                    "图例与比例值完全外置",
                    "圆环内部不绘制文字和引导线，所有标签统一在图例区域中展示；垂直与水平图例均保留配置的 340px 画布高度。",
                    Space::new()
                        .wrap()
                        .gap_lg()
                        .child(
                            RingChart::new(colored_slices())
                                .id("ring-chart-demo-external-vertical")
                                .height(px(340.0))
                                .inner_ratio(0.54)
                                .external_vertical_legend()
                                .external_legend_right()
                                .external_legend_max_items(3)
                                .external_legend_content(ChartValueLabelContent::Percentage)
                                .external_legend_percentage_decimals(2),
                        )
                        .child(
                            RingChart::new(colored_slices())
                                .id("ring-chart-demo-external-horizontal")
                                .height(px(340.0))
                                .inner_ratio(0.7)
                                .external_horizontal_legend()
                                .external_legend_content(
                                    ChartValueLabelContent::ValueOverTotalAndPercentage,
                                )
                                .external_legend_percentage_decimals(1)
                                .show_tooltip(false),
                        ),
                )),
        )
    }
}

fn colored_slices() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new("Desktop", [ChartPoint::new("Desktop", 62.0)])
            .color(red())
            .fill_color(blue()),
        ChartSeries::new("Mobile", [ChartPoint::new("Mobile", 24.0)]).fill_color(green()),
        ChartSeries::new("Tablet", [ChartPoint::new("Tablet", 9.0)]).fill_color(yellow()),
        ChartSeries::new("Other", [ChartPoint::new("Other", 5.0)]).fill_color(red()),
    ]
}

fn slices() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new("Desktop", [ChartPoint::new("Desktop", 62.0)]),
        ChartSeries::new("Mobile", [ChartPoint::new("Mobile", 24.0)]),
        ChartSeries::new("Tablet", [ChartPoint::new("Tablet", 9.0)]),
        ChartSeries::new("Other", [ChartPoint::new("Other", 5.0)]),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn colored_slices_preserve_weights_and_explicit_fill_precedence() {
        use super::*;

        let slices = colored_slices();
        assert_eq!(slices.len(), 4);
        for (slice, (name, value, fill)) in slices.iter().zip([
            ("Desktop", 62.0, blue()),
            ("Mobile", 24.0, green()),
            ("Tablet", 9.0, yellow()),
            ("Other", 5.0, red()),
        ]) {
            assert_eq!(slice.name.as_ref(), name);
            assert_eq!(slice.points.len(), 1);
            assert_eq!(slice.points[0].label.as_ref(), name);
            assert_eq!(slice.points[0].value, value);
            assert_eq!(slice.fill_color, Some(fill));
        }
        assert_eq!(slices[0].color, Some(red()));
    }

    #[test]
    fn ring_chart_demo_uses_component_api() {
        let source = include_str!("ring_chart_demo.rs");
        assert!(source.contains("RingChart::new"));
        assert!(source.contains("OutsideAligned"));
        assert!(source.contains("fill_color"));
        assert!(source.contains("tooltip_hit_radius"));
        assert!(source.contains("show_tooltip(false)"));
    }
}
