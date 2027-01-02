use gpui::{AnyView, App, Context, Render, Window, green, prelude::*, px, red, rgb};
use liora_components::layout_helpers::{page, section, showcase_card_wide};
use liora_components::{CandlestickChart, CandlestickPoint, ChartValueLabelContent, Space};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| CandlestickChartDemo).into()
}

struct CandlestickChartDemo;

impl Render for CandlestickChartDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "CandlestickChart K 线图",
            "使用 GPUI 原生 canvas 绘制 OHLC 蜡烛图，适合金融行情、交易系统和高低区间监控。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "Chart showcase",
                    "K 线图示例统一使用宽卡片承载，保持图表尺寸、标题和说明层级一致。",
                    Space::new()
                        .vertical()
                        .gap_lg()
                        .child(showcase_card_wide(
                            "基础 OHLC + hover tooltip",
                            "每根蜡烛包含 open/high/low/close；鼠标悬停可查看完整数值。",
                            CandlestickChart::new(market_points())
                                .id("candlestick-demo-basic")
                                .height(px(380.0))
                                .show_legend(true)
                                .tooltip_hit_radius(px(12.0)),
                        ))
                        .child(showcase_card_wide(
                            "自定义涨跌色与实体宽度",
                            "可按产品风格调整上涨/下跌颜色、蜡烛实体宽度和 wick 粗细。",
                            CandlestickChart::new(market_points())
                                .id("candlestick-demo-custom")
                                .height(px(360.0))
                                .up_color(rgb(0x14b8a6).into())
                                .down_color(rgb(0xf43f5e).into())
                                .body_width(px(12.0))
                                .wick_width(px(2.0))
                                .max_axis_labels(6),
                        ))
                        .child(showcase_card_wide(
                            "密集数据降采样 + 收盘价标签",
                            "降采样保留首尾和最高、最低价对应的蜡烛。悬停查看 D12 的最高价 180 和 D26 的最低价 80。",
                            CandlestickChart::new(dense_points())
                                .id("candlestick-demo-dense")
                                .height(px(400.0))
                                .up_color(green())
                                .down_color(red())
                                .max_render_points(36)
                                .max_axis_labels(8)
                                .max_value_labels(10)
                                .show_value_labels(true)
                                .value_label_content(ChartValueLabelContent::Value),
                        ))
                        .child(showcase_card_wide(
                            "有限极端 OHLC",
                            "自动范围与蜡烛实体使用同一有限数值映射。",
                            extreme_chart(),
                        )),
                )),
        )
    }
}

pub fn market_points() -> Vec<CandlestickPoint> {
    vec![
        CandlestickPoint::new("Mon", 102.0, 112.0, 98.0, 109.0).volume(12_400.0),
        CandlestickPoint::new("Tue", 109.0, 115.0, 104.0, 106.0).volume(15_800.0),
        CandlestickPoint::new("Wed", 106.0, 121.0, 105.0, 118.0).volume(18_600.0),
        CandlestickPoint::new("Thu", 118.0, 124.0, 111.0, 114.0).volume(16_100.0),
        CandlestickPoint::new("Fri", 114.0, 128.0, 113.0, 126.0).volume(21_900.0),
        CandlestickPoint::new("Mon+1", 126.0, 132.0, 120.0, 123.0).volume(19_300.0),
        CandlestickPoint::new("Tue+1", 123.0, 136.0, 122.0, 134.0).volume(24_100.0),
    ]
}

pub fn dense_points() -> Vec<CandlestickPoint> {
    (0..72)
        .map(|index| {
            let base = 110.0 + (index as f64 * 0.42) + ((index % 7) as f64 - 3.0) * 1.8;
            let open = base + ((index % 5) as f64 - 2.0) * 0.9;
            let close = base + (((index + 2) % 5) as f64 - 2.0) * 1.2;
            // Place the longest wicks away from both endpoints to expose lost extrema.
            let high = if index == 11 {
                180.0
            } else {
                open.max(close) + 3.0 + (index % 4) as f64
            };
            let low = if index == 25 {
                80.0
            } else {
                open.min(close) - 2.6 - (index % 3) as f64
            };
            CandlestickPoint::new(format!("D{}", index + 1), open, high, low, close)
                .volume(8_000.0 + index as f64 * 150.0)
        })
        .collect()
}

pub fn extreme_chart() -> CandlestickChart {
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

#[cfg(test)]
mod tests {
    use super::*;

    struct ExtremeCandle;
    impl Render for ExtremeCandle {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div().w(px(640.0)).child(extreme_chart())
        }
    }

    #[gpui::test]
    fn finite_chart_boundary_gallery_candlestick_paints_real_body(cx: &mut gpui::TestAppContext) {
        cx.update(liora_components::init_liora);
        let handle = cx.add_window(|_, _| ExtremeCandle);
        cx.update_window(handle.into(), |_, window, cx| {
            window.resize(gpui::size(px(800.0), px(400.0)));
            window.draw(cx);
            let bodies = window
                .painted_quads()
                .into_iter()
                .filter(|quad| {
                    quad.background == gpui::Background::from(gpui::blue())
                        && quad.bounds.size.height.0 > 50.0
                })
                .count();
            assert_eq!(bodies, 1);
        })
        .unwrap();
    }
}
