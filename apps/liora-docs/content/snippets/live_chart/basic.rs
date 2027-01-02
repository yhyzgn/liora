//! LiveChart real-time streaming telemetry curve example.

use gpui::{AppContext, Context, Entity, IntoElement, Render, Task, Window, px, rgb};
use liora_components::{LiveChart, LiveChartSeries};
use std::time::Duration;

pub(crate) struct LiveChartBasic {
    chart: Entity<LiveChart>,
    tick: usize,
    _stream_task: Task<()>,
}

pub(crate) fn live_chart_basic(cx: &mut gpui::App) -> Entity<LiveChartBasic> {
    cx.new(LiveChartBasic::new)
}

impl LiveChartBasic {
    fn new(cx: &mut Context<Self>) -> Self {
        let chart = cx.new(|cx| {
            LiveChart::new(32, cx)
                .id("docs-live-chart-basic")
                .title("CPU Telemetry")
                .unit("%")
                .y_domain(0.0, 100.0)
                .width(px(420.0))
                .height(px(140.0))
                .series(
                    LiveChartSeries::new("Total")
                        .color(rgb(0x38bdf8).into())
                        .samples([24.0, 31.0, 42.0, 38.0, 51.0, 46.0, 41.0, 48.0]),
                )
                .series(
                    LiveChartSeries::new("Kernel")
                        .color(rgb(0x818cf8).into())
                        .dashed()
                        .fill_opacity(0.12)
                        .samples([8.0, 10.0, 14.0, 12.0, 17.0, 14.0, 12.0, 15.0]),
                )
        });
        let _stream_task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(650))
                    .await;
                let Ok(()) = this.update(cx, |demo, cx| {
                    demo.tick = demo.tick.wrapping_add(1);
                    let phase = demo.tick as f64 * 0.55;
                    let total =
                        (44.0 + phase.sin() * 22.0 + (phase * 1.9).cos() * 9.0).clamp(10.0, 94.0);
                    let kernel = (total * 0.32 + (phase * 1.2).sin().abs() * 3.0).clamp(4.0, total);
                    demo.chart
                        .update(cx, |chart, cx| chart.push_frame(&[total, kernel], cx));
                }) else {
                    break;
                };
            }
        });
        Self {
            chart,
            tick: 0,
            _stream_task,
        }
    }
}

impl Render for LiveChartBasic {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.chart.clone()
    }
}
