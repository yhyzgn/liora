use gpui::px;
use liora_components::{CandlestickChart, CandlestickPoint};

pub fn candlestick_chart_extreme() -> CandlestickChart {
    CandlestickChart::new([CandlestickPoint::new(
        "Extreme",
        -1e308,
        f64::MAX,
        -f64::MAX,
        1e308,
    )])
    .height(px(240.0))
    .show_axis(false)
    .show_grid(false)
    .show_legend(false)
    .up_color(gpui::blue())
}
