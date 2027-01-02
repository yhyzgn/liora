use gpui::{App, AppContext, Context, Entity, Render, Window, div, prelude::*, px, rgb};
use liora_components::{Button, LiveChart, LiveChartCurve, LiveChartSeries, Space, Text, Title};

pub fn render(cx: &mut App) -> Entity<LiveChartDemo> {
    cx.new(LiveChartDemo::new)
}

pub struct LiveChartDemo {
    cpu: Entity<LiveChart>,
    step_history: Entity<LiveChart>,
    cores: Vec<Entity<LiveChart>>,
    tick: usize,
}

impl LiveChartDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let cpu = cx.new(|cx| {
            LiveChart::new(40, cx)
                .id("gallery-live-cpu")
                .title("CPU Telemetry")
                .unit("%")
                .y_domain(0.0, 100.0)
                .height(px(160.0))
                .series(
                    LiveChartSeries::new("Total")
                        .color(rgb(0x38bdf8).into())
                        .samples([
                            26.0, 29.0, 34.0, 31.0, 42.0, 48.0, 45.0, 52.0, 41.0, 38.0, 44.0, 49.0,
                            54.0, 46.0, 41.0, 39.0, 43.0, 47.0, 44.0, 41.0,
                        ]),
                )
                .series(
                    LiveChartSeries::new("Kernel")
                        .color(rgb(0x818cf8).into())
                        .dashed()
                        .fill_opacity(0.12)
                        .samples([
                            8.0, 9.0, 11.0, 10.0, 14.0, 16.0, 13.0, 18.0, 12.0, 11.0, 14.0, 15.0,
                            17.0, 14.0, 12.0, 11.0, 13.0, 15.0, 13.0, 12.0,
                        ]),
                )
        });

        let step_history = cx.new(|cx| {
            LiveChart::new(32, cx)
                .id("gallery-live-step")
                .title("Stepped Spike History")
                .unit("%")
                .curve(LiveChartCurve::Step)
                .y_domain(0.0, 100.0)
                .height(px(130.0))
                .series(
                    LiveChartSeries::new("CPU")
                        .color(rgb(0x22d3ee).into())
                        .samples([
                            14.0, 16.0, 15.0, 28.0, 15.0, 14.0, 18.0, 82.0, 22.0, 19.0, 17.0, 16.0,
                            14.0, 15.0, 19.0, 54.0, 21.0, 17.0, 15.0, 18.0, 74.0, 68.0, 22.0, 16.0,
                        ]),
                )
        });

        let core_specs: [(&str, u32, [f64; 10]); 8] = [
            (
                "P0",
                0x38bdf8,
                [42.0, 56.0, 48.0, 24.0, 54.0, 62.0, 74.0, 68.0, 52.0, 44.0],
            ),
            (
                "P1",
                0x38bdf8,
                [38.0, 28.0, 44.0, 50.0, 61.0, 54.0, 72.0, 80.0, 62.0, 48.0],
            ),
            (
                "P2",
                0x38bdf8,
                [64.0, 58.0, 49.0, 21.0, 46.0, 58.0, 50.0, 66.0, 62.0, 52.0],
            ),
            (
                "P3",
                0x38bdf8,
                [58.0, 32.0, 18.0, 45.0, 70.0, 56.0, 64.0, 58.0, 48.0, 54.0],
            ),
            (
                "E0",
                0x818cf8,
                [26.0, 16.0, 22.0, 28.0, 20.0, 34.0, 26.0, 42.0, 48.0, 38.0],
            ),
            (
                "E1",
                0x818cf8,
                [34.0, 20.0, 24.0, 16.0, 14.0, 26.0, 22.0, 38.0, 44.0, 30.0],
            ),
            (
                "E2",
                0x818cf8,
                [22.0, 18.0, 26.0, 42.0, 32.0, 20.0, 24.0, 28.0, 22.0, 20.0],
            ),
            (
                "E3",
                0x818cf8,
                [18.0, 24.0, 16.0, 28.0, 38.0, 46.0, 34.0, 26.0, 28.0, 32.0],
            ),
        ];

        let cores = core_specs
            .into_iter()
            .map(|(label, color, seed)| {
                cx.new(|cx| {
                    LiveChart::new(16, cx)
                        .id(format!("gallery-live-core-{label}"))
                        .title(label)
                        .compact()
                        .y_domain(0.0, 100.0)
                        .series(
                            LiveChartSeries::new(label)
                                .color(rgb(color).into())
                                .fill_opacity(0.24)
                                .samples(seed),
                        )
                })
            })
            .collect();

        Self {
            cpu,
            step_history,
            cores,
            tick: 0,
        }
    }

    fn push_next_tick(&mut self, cx: &mut Context<Self>) {
        self.tick = self.tick.wrapping_add(1);
        let phase = self.tick as f64 * 0.65;
        let total = (44.0 + phase.sin() * 24.0 + (phase * 2.1).cos() * 10.0).clamp(8.0, 96.0);
        let kernel = (total * 0.30 + (phase * 1.3).sin().abs() * 4.0).clamp(3.0, total);
        self.cpu
            .update(cx, |chart, cx| chart.push_frame(&[total, kernel], cx));
        for (idx, core) in self.cores.iter().enumerate() {
            let offset = phase + idx as f64 * 0.85;
            let base = if idx < 4 { 48.0 } else { 26.0 };
            let val = (base + offset.sin() * 24.0 + (offset * 1.7).cos() * 9.0).clamp(5.0, 95.0);
            core.update(cx, |chart, cx| chart.push_sample(0, val, cx));
        }
    }
}

impl Render for LiveChartDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paused = self.cpu.read(cx).is_paused();
        let cpu = self.cpu.clone();
        let demo = cx.weak_entity();

        Space::new()
            .vertical()
            .gap_xl()
            .child(
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(Title::new("Live Telemetry Curve").h3())
                    .child(
                        Text::new("环形缓冲实时波形：支持平滑/阶梯曲线、双通道对比、暂停采集与悬停十字准星读数。")
                            .sm(),
                    )
                    .child(
                        Space::new()
                            .gap_sm()
                            .child(
                                Button::new("追加采样点")
                                    .id("live-chart-tick-btn")
                                    .primary()
                                    .small()
                                    .on_click(move |_, _, cx| {
                                        if let Some(demo) = demo.upgrade() {
                                            demo.update(cx, |this, cx| this.push_next_tick(cx));
                                        }
                                    }),
                            )
                            .child(
                                Button::new(if paused { "恢复采集" } else { "暂停采集" })
                                    .id("live-chart-pause-btn")
                                    .small()
                                    .on_click(move |_, _, cx| {
                                        cpu.update(cx, |chart, cx| {
                                            chart.set_paused(!chart.is_paused(), cx);
                                        });
                                    }),
                            ),
                    )
                    .child(self.cpu.clone()),
            )
            .child(
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(Title::new("Multi-Core Compact Grid (P0–P3 / E0–E3)").h3())
                    .child(
                        div()
                            .grid()
                            .grid_cols(4)
                            .gap_2()
                            .children(self.cores.iter().cloned()),
                    ),
            )
            .child(
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(Title::new("Stepped Telemetry Curve").h3())
                    .child(self.step_history.clone()),
            )
    }
}
