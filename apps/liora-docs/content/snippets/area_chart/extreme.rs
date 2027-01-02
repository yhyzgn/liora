use gpui::px;
use liora_components::{AreaChart, ChartPoint, ChartSeries};

pub fn area_chart_extreme() -> AreaChart {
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
