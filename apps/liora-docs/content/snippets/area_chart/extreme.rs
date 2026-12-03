use gpui::px;
use liora_components::{AreaChart, ChartPoint, ChartSeries};

pub fn area_chart_extreme() -> AreaChart {
    AreaChart::new([1.0, 1.0, -1.0, -1.0].map(|sign| {
        ChartSeries::new(
            "Extreme",
            [
                ChartPoint::new("A", sign * 1e308),
                ChartPoint::new("B", sign * 1e308),
            ],
        )
    }))
    .height(px(240.0))
    .stacked()
}
