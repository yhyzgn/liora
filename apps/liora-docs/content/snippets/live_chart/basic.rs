//! LiveChart real-time streaming telemetry curve example.

use gpui::{AppContext, Context, Entity, IntoElement, Render, Window, px, rgb};
use liora_components::{LiveChart, LiveChartSeries};

struct LiveChartBasic {
    chart: Entity<LiveChart>,
}

impl LiveChartBasic {
    fn new(cx: &mut Context<Self>) -> Self {
        let chart = cx.new(|cx| {
            LiveChart::new(32, cx)
                .id("docs-live-chart-basic")
                .title("CPU Telemetry")
                .unit("%")
                .y_domain(0.0, 100.0)
                .height(px(140.0))
                .series(
                    LiveChartSeries::new("Total")
                        .color(rgb(0x38bdf8).into())
                        .samples([24.0, 31.0, 42.0, 38.0, 51.0, 46.0, 41.0, 48.0]),
                )
        });
        Self { chart }
    }
}

impl Render for LiveChartBasic {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.chart.clone()
    }
}
