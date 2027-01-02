use gpui::{AnyView, App, Context, Render, Window, blue, green, prelude::*, px};
use liora_components::layout_helpers::{page, section};
use liora_components::{AreaChart, ChartPoint, ChartSeries, ChartValueLabelContent, Space};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| AreaChartDemo).into()
}

struct AreaChartDemo;

impl Render for AreaChartDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "AreaChart 面积图",
            "使用填充路径展示趋势规模，支持叠加、堆叠面积，以及叠加模式下的 hover tooltip。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "基础面积",
                    "突出趋势线下方的累计规模。",
                    AreaChart::new(visitor_series())
                        .id("area-chart-demo-basic")
                        .height(px(380.0)),
                ))
                .child(section(
                    "多序列叠加 + hover tooltip",
                    "多条半透明面积用于对比趋势；叠加模式下鼠标靠近点位会显示最近点。",
                    AreaChart::new(multi_series())
                        .id("area-chart-demo-overlay")
                        .height(px(400.0))
                        .y_domain(0.0, 100.0)
                        .tooltip_hit_radius(px(18.0)),
                ))
                .child(section(
                    "平滑、颜色与百分比标签",
                    "序列颜色、填充透明度、线条粗细和平滑策略都可单独配置。",
                    AreaChart::new(custom_series())
                        .id("area-chart-demo-custom")
                        .height(px(400.0))
                        .y_domain(0.0, 100.0)
                        .smooth(true)
                        .value_label_content(ChartValueLabelContent::ValueAndPercentage)
                        .percentage_decimals(1),
                ))
                .child(section(
                    "堆叠面积",
                    "正值与负值分别从零向上、向下累计；负向调整不再覆盖正向渠道。",
                    AreaChart::new(signed_stacked_series())
                        .id("area-chart-demo-stacked")
                        .height(px(400.0))
                        .stacked(),
                ))
                .child(section(
                    "大数据降采样",
                    "填充和轮廓限制在绘图区内。叠加模式悬停可查看原始值。",
                    AreaChart::new(dense_series())
                        .id("area-chart-demo-downsample")
                        .height(px(400.0))
                        .stacked()
                        .max_render_points(160),
                ))
                .child(section(
                    "有限极端堆叠",
                    "有限输入累计超出浮点范围时，边界保持有限；超出可表示范围的色带会被截断。",
                    extreme_chart(),
                )),
        )
    }
}

pub fn visitor_series() -> Vec<ChartSeries> {
    vec![ChartSeries::new(
        "Visitors",
        [
            ChartPoint::new("Mon", 24.0),
            ChartPoint::new("Tue", 32.0),
            ChartPoint::new("Wed", 45.0),
            ChartPoint::new("Thu", 52.0),
            ChartPoint::new("Fri", 61.0),
            ChartPoint::new("Sat", 72.0),
            ChartPoint::new("Sun", 68.0),
        ],
    )]
}

pub fn custom_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new(
            "Desktop",
            [
                ChartPoint::new("Mon", 28.0),
                ChartPoint::new("Tue", 34.0),
                ChartPoint::new("Wed", 38.0),
                ChartPoint::new("Thu", 44.0),
                ChartPoint::new("Fri", 50.0),
            ],
        )
        .stroke_color(blue())
        .fill_color(blue().opacity(0.36))
        .stroke_width(px(3.0))
        .smooth(true),
        ChartSeries::new(
            "Mobile",
            [
                ChartPoint::new("Mon", 18.0),
                ChartPoint::new("Tue", 25.0),
                ChartPoint::new("Wed", 32.0),
                ChartPoint::new("Thu", 39.0),
                ChartPoint::new("Fri", 48.0),
            ],
        )
        .stroke_color(green())
        .fill_color(green().opacity(0.24))
        .stroke_width(px(2.2))
        .smooth(false),
    ]
}

fn signed_stacked_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new(
            "Desktop",
            [ChartPoint::new("Mon", 10.0), ChartPoint::new("Tue", 8.0)],
        ),
        ChartSeries::new(
            "Adjustments",
            [ChartPoint::new("Mon", -5.0), ChartPoint::new("Tue", -3.0)],
        ),
        ChartSeries::new(
            "Mobile",
            [ChartPoint::new("Mon", 2.0), ChartPoint::new("Tue", 4.0)],
        ),
    ]
}

pub fn dense_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new(
            "Desktop",
            (0..1_800).map(|index| {
                let wave = ((index as f64) / 32.0).sin() * 14.0;
                ChartPoint::new(format!("T{index}"), 42.0 + wave)
            }),
        ),
        ChartSeries::new(
            "Mobile",
            (0..1_800).map(|index| {
                let wave = ((index as f64) / 27.0).cos() * 10.0;
                let spike = if index % 360 == 0 { 24.0 } else { 0.0 };
                ChartPoint::new(format!("T{index}"), 28.0 + wave + spike)
            }),
        ),
    ]
}

pub fn multi_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new(
            "Desktop",
            [
                ChartPoint::new("Mon", 28.0),
                ChartPoint::new("Tue", 34.0),
                ChartPoint::new("Wed", 38.0),
                ChartPoint::new("Thu", 44.0),
                ChartPoint::new("Fri", 50.0),
            ],
        ),
        ChartSeries::new(
            "Mobile",
            [
                ChartPoint::new("Mon", 18.0),
                ChartPoint::new("Tue", 25.0),
                ChartPoint::new("Wed", 32.0),
                ChartPoint::new("Thu", 39.0),
                ChartPoint::new("Fri", 48.0),
            ],
        ),
    ]
}

pub fn extreme_chart() -> AreaChart {
    // Vary finite-extreme magnitudes across five categories so the stacked bands
    // show distinct slopes while still reaching the full (-f64::MAX, f64::MAX)
    // saturation boundary at the peak and trough.
    AreaChart::new([
        ChartSeries::new(
            "Peak +",
            [
                ChartPoint::new("A", 3.5e307),
                ChartPoint::new("B", 7.2e307),
                ChartPoint::new("C", 1.0e308),
                ChartPoint::new("D", 6.4e307),
                ChartPoint::new("E", 4.8e307),
            ],
        ),
        ChartSeries::new(
            "Surge +",
            [
                ChartPoint::new("A", 2.5e307),
                ChartPoint::new("B", 5.8e307),
                ChartPoint::new("C", 1.0e308),
                ChartPoint::new("D", 4.6e307),
                ChartPoint::new("E", 3.2e307),
            ],
        ),
        ChartSeries::new(
            "Offset -",
            [
                ChartPoint::new("A", -3.0e307),
                ChartPoint::new("B", -1.0e308),
                ChartPoint::new("C", -5.2e307),
                ChartPoint::new("D", -7.8e307),
                ChartPoint::new("E", -4.0e307),
            ],
        ),
        ChartSeries::new(
            "Drawdown -",
            [
                ChartPoint::new("A", -2.2e307),
                ChartPoint::new("B", -1.0e308),
                ChartPoint::new("C", -3.8e307),
                ChartPoint::new("D", -6.2e307),
                ChartPoint::new("E", -2.6e307),
            ],
        ),
    ])
    .height(px(240.0))
    .stacked()
}

#[cfg(test)]
mod tests {
    #[test]
    fn finite_chart_boundary_area_caller_keeps_signed_extremes() {
        let chart = super::extreme_chart();
        assert_eq!(
            liora_components::chart::stacked_domain(chart.series()),
            Some((-f64::MAX, f64::MAX))
        );
        assert_eq!(chart.series().len(), 4);
    }

    #[test]
    fn signed_stacked_fixture_keeps_series_order_values_and_domain() {
        use super::*;

        let series = signed_stacked_series();
        assert_eq!(series.len(), 3);
        for (current, (name, values)) in series.iter().zip([
            ("Desktop", [10.0, 8.0]),
            ("Adjustments", [-5.0, -3.0]),
            ("Mobile", [2.0, 4.0]),
        ]) {
            assert_eq!(current.name.as_ref(), name);
            assert_eq!(current.points.len(), 2);
            for (point, (label, value)) in current
                .points
                .iter()
                .zip(["Mon", "Tue"].into_iter().zip(values))
            {
                assert_eq!(point.label.as_ref(), label);
                assert_eq!(point.value, value);
            }
        }
        assert_eq!(
            liora_components::stacked_domain(&series),
            Some((-5.0, 12.0))
        );
    }
}
