use gpui::{App, AppContext, Context, Entity, Render, Task, Window, div, prelude::*, px, rgb};
use liora_components::{Button, LiveChart, LiveChartCurve, LiveChartSeries, Space, Text, Title};
use std::time::Duration;

pub fn render(cx: &mut App) -> Entity<LiveChartDemo> {
    cx.new(LiveChartDemo::new)
}

pub struct LiveChartDemo {
    cpu: Entity<LiveChart>,
    step_history: Entity<LiveChart>,
    cores: Vec<Entity<LiveChart>>,
    tick: usize,
    // Keep the periodic telemetry task owned by the demo so navigating away drops it cleanly.
    _stream_task: Task<()>,
}

impl LiveChartDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let interval = Duration::from_millis(600);
        let cpu_seed: Vec<f64> = (0..41)
            .map(|i| {
                let p = i as f64 * 0.28;
                (44.0 + p.sin() * 18.0 + (p * 1.7).cos() * 9.0).clamp(12.0, 92.0)
            })
            .collect();
        let kernel_seed: Vec<f64> = cpu_seed
            .iter()
            .enumerate()
            .map(|(i, &total)| {
                let p = i as f64 * 0.35;
                (total * 0.30 + p.sin().abs() * 4.0).clamp(4.0, total)
            })
            .collect();

        let cpu = cx.new(|cx| {
            LiveChart::new(40, cx)
                .id("gallery-live-cpu")
                .title("CPU Telemetry")
                .unit("%")
                .sample_interval(interval)
                .y_domain(0.0, 100.0)
                .height(px(160.0))
                .series(
                    LiveChartSeries::new("Total")
                        .color(rgb(0x38bdf8).into())
                        .samples(cpu_seed),
                )
                .series(
                    LiveChartSeries::new("Kernel")
                        .color(rgb(0x818cf8).into())
                        .dashed()
                        .fill_opacity(0.12)
                        .samples(kernel_seed),
                )
        });

        let step_history = cx.new(|cx| {
            LiveChart::new(32, cx)
                .id("gallery-live-step")
                .title("Stepped Spike History")
                .unit("%")
                .sample_interval(interval)
                .curve(LiveChartCurve::Step)
                .y_domain(0.0, 100.0)
                .height(px(130.0))
                .series(
                    LiveChartSeries::new("CPU")
                        .color(rgb(0x22d3ee).into())
                        .samples([
                            14.0, 16.0, 15.0, 28.0, 15.0, 14.0, 18.0, 82.0, 22.0, 19.0, 17.0, 16.0,
                            14.0, 15.0, 19.0, 54.0, 21.0, 17.0, 15.0, 18.0, 74.0, 68.0, 22.0, 16.0,
                            15.0, 19.0, 24.0, 18.0, 16.0, 48.0, 22.0, 18.0, 16.0,
                        ]),
                )
        });

        let core_specs: [(&str, u32, f64); 8] = [
            ("P0", 0x38bdf8, 50.0),
            ("P1", 0x38bdf8, 46.0),
            ("P2", 0x38bdf8, 54.0),
            ("P3", 0x38bdf8, 48.0),
            ("E0", 0x818cf8, 28.0),
            ("E1", 0x818cf8, 24.0),
            ("E2", 0x818cf8, 30.0),
            ("E3", 0x818cf8, 26.0),
        ];

        let cores = core_specs
            .into_iter()
            .enumerate()
            .map(|(idx, (label, color, base))| {
                let seed: Vec<f64> = (0..17)
                    .map(|i| {
                        let p = i as f64 * 0.42 + idx as f64 * 0.85;
                        (base + p.sin() * 18.0 + (p * 1.5).cos() * 7.0).clamp(6.0, 94.0)
                    })
                    .collect();
                cx.new(|cx| {
                    LiveChart::new(16, cx)
                        .id(format!("gallery-live-core-{label}"))
                        .title(label)
                        .unit("%")
                        .sample_interval(interval)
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

        let _stream_task = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(interval).await;
                let Ok(()) = this.update(cx, |demo, cx| demo.push_next_tick(cx)) else {
                    break;
                };
            }
        });

        Self {
            cpu,
            step_history,
            cores,
            tick: 41,
            _stream_task,
        }
    }

    fn set_all_paused(&self, paused: bool, cx: &mut Context<Self>) {
        self.cpu
            .update(cx, |chart, cx| chart.set_paused(paused, cx));
        self.step_history
            .update(cx, |chart, cx| chart.set_paused(paused, cx));
        for core in &self.cores {
            core.update(cx, |chart, cx| chart.set_paused(paused, cx));
        }
    }

    fn push_next_tick(&mut self, cx: &mut Context<Self>) {
        self.tick = self.tick.wrapping_add(1);
        let phase = self.tick as f64 * 0.28;
        let total = (44.0 + phase.sin() * 18.0 + (phase * 1.7).cos() * 9.0).clamp(12.0, 92.0);
        let kernel = (total * 0.30 + (phase * 1.25).sin().abs() * 4.0).clamp(4.0, total);
        self.cpu
            .update(cx, |chart, cx| chart.push_frame(&[total, kernel], cx));
        let spike = if self.tick.is_multiple_of(9) {
            (60.0 + (phase * 1.9).sin().abs() * 28.0).clamp(54.0, 92.0)
        } else {
            (18.0 + (phase * 0.9).cos().abs() * 14.0).clamp(10.0, 36.0)
        };
        self.step_history
            .update(cx, |chart, cx| chart.push_sample(0, spike, cx));
        for (idx, core) in self.cores.iter().enumerate() {
            let offset = self.tick as f64 * 0.42 + idx as f64 * 0.85;
            let base = if idx < 4 { 48.0 } else { 26.0 };
            let val = (base + offset.sin() * 18.0 + (offset * 1.5).cos() * 7.0).clamp(6.0, 94.0);
            core.update(cx, |chart, cx| chart.push_sample(0, val, cx));
        }
    }
}

impl Render for LiveChartDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paused = self.cpu.read(cx).is_paused();
        let demo = cx.weak_entity();
        let toggle_demo = demo.clone();

        Space::new()
            .vertical()
            .gap_xl()
            .child(
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(Title::new("Live Telemetry Curve").h3())
                    .child(
                        Text::new("环形缓冲实时波形：自动流式滚动采集，支持平滑/阶梯曲线、双通道对比、暂停采集与悬停十字准星读数。")
                            .sm(),
                    )
                    .child(
                        Space::new()
                            .gap_sm()
                            .child(
                                Button::new(if paused { "恢复采集" } else { "暂停采集" })
                                    .id("live-chart-pause-btn")
                                    .primary()
                                    .small()
                                    .on_click(move |_, _, cx| {
                                        if let Some(demo) = toggle_demo.upgrade() {
                                            demo.update(cx, |this, cx| {
                                                let next = !this.cpu.read(cx).is_paused();
                                                this.set_all_paused(next, cx);
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(
                                Button::new("单步采样")
                                    .id("live-chart-tick-btn")
                                    .small()
                                    .on_click(move |_, _, cx| {
                                        if let Some(demo) = demo.upgrade() {
                                            demo.update(cx, |this, cx| {
                                                let was_paused = this.cpu.read(cx).is_paused();
                                                if was_paused {
                                                    this.set_all_paused(false, cx);
                                                }
                                                this.push_next_tick(cx);
                                                if was_paused {
                                                    this.set_all_paused(true, cx);
                                                }
                                            });
                                        }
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
