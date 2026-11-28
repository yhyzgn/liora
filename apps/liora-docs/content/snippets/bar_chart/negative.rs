use gpui::px;
use liora_components::{BarChart, ChartPoint, ChartSeries};

pub fn bar_chart_negative() -> BarChart {
    BarChart::new([ChartSeries::new(
        "Change",
        [ChartPoint::new("A", -2.0), ChartPoint::new("B", -1.0)],
    )])
    .id("docs-bar-chart-negative")
    .height(px(260.0))
}
