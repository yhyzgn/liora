//! LineChart real-time streaming telemetry curve example.

use gpui::{AppContext, Context, Entity, IntoElement, Render, Task, Window, px, rgb};
use liora_components::{LineChart, LineChartStream, LineChartStreamSeries};
use std::time::Duration;

pub(crate) struct LineChartStreamDemo {
    chart: Entity<LineChartStream>,
    tick: usize,
    _stream_task: Task<()>,
}

pub(crate) fn line_chart_stream_demo(cx: &mut gpui::App) -> Entity<LineChartStreamDemo> {
    cx.new(LineChartStreamDemo::new)
}

impl LineChartStreamDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let interval = Duration::from_millis(600);
        let total_seed: Vec<f64> = (0..33)
            .map(|i| {
                let p = i as f64 * 0.30;
                (44.0 + p.sin() * 18.0 + (p * 1.7).cos() * 8.0).clamp(12.0, 92.0)
            })
            .collect();
        let kernel_seed: Vec<f64> = total_seed
            .iter()
            .enumerate()
            .map(|(i, &t)| (t * 0.32 + (i as f64 * 0.4).sin().abs() * 3.0).clamp(4.0, t))
            .collect();

        let chart = cx.new(|cx| {
            LineChart::stream(32, cx)
                .id("docs-line-chart-stream")
                .title("CPU Telemetry")
                .unit("%")
                .sample_interval(interval)
                .y_domain(0.0, 100.0)
                .width(px(440.0))
                .height(px(148.0))
                .series(
                    LineChartStreamSeries::new("Total")
                        .color(rgb(0x38bdf8).into())
                        .samples(total_seed),
                )
                .series(
                    LineChartStreamSeries::new("Kernel")
                        .color(rgb(0x818cf8).into())
                        .dashed()
                        .fill_opacity(0.12)
                        .samples(kernel_seed),
                )
        });
        let _stream_task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(interval).await;
                let Ok(()) = this.update(cx, |demo, cx| {
                    demo.tick = demo.tick.wrapping_add(1);
                    let phase = demo.tick as f64 * 0.30;
                    let total =
                        (44.0 + phase.sin() * 18.0 + (phase * 1.7).cos() * 8.0).clamp(12.0, 92.0);
                    let kernel = (total * 0.32 + (phase * 1.3).sin().abs() * 3.0).clamp(4.0, total);
                    demo.chart
                        .update(cx, |chart, cx| chart.push_frame(&[total, kernel], cx));
                }) else {
                    break;
                };
            }
        });
        Self {
            chart,
            tick: 33,
            _stream_task,
        }
    }
}

impl Render for LineChartStreamDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.chart.clone()
    }
}
