use gpui::px;
use liora_components::{AreaChart, ChartPoint, ChartSeries};

pub fn area_chart_stacked() -> AreaChart {
    AreaChart::new([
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
    ])
    .height(px(300.0))
    .stacked()
}
