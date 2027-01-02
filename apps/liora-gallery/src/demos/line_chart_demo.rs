use gpui::{
    AnyView, App, Context, Entity, Render, Task, Window, blue, div, green, prelude::*, px, rgb,
};
use liora_components::layout_helpers::{page, section};
use liora_components::{
    Button, ChartLineStyle, ChartPoint, ChartSeries, ChartValueLabelContent, LineChart,
    LineChartStream, LineChartStreamCurve, LineChartStreamSeries, Space,
};
use std::time::Duration;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(LineChartDemo::new).into()
}

struct LineChartDemo {
    live_cpu: Entity<LineChartStream>,
    live_step: Entity<LineChartStream>,
    live_cores: Vec<Entity<LineChartStream>>,
    tick: usize,
    // Drop the streaming timer cleanly when navigating away from LineChartDemo.
    _stream_task: Task<()>,
}

impl LineChartDemo {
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

        let live_cpu = cx.new(|cx| {
            LineChart::stream(40, cx)
                .id("line-chart-demo-live-cpu")
                .title("CPU Telemetry")
                .unit("%")
                .sample_interval(interval)
                .y_domain(0.0, 100.0)
                .height(px(160.0))
                .series(
                    LineChartStreamSeries::new("Total")
                        .color(rgb(0x38bdf8).into())
                        .samples(cpu_seed),
                )
                .series(
                    LineChartStreamSeries::new("Kernel")
                        .color(rgb(0x818cf8).into())
                        .dashed()
                        .fill_opacity(0.12)
                        .samples(kernel_seed),
                )
        });

        let live_step = cx.new(|cx| {
            LineChart::stream(32, cx)
                .id("line-chart-demo-live-step")
                .title("Stepped Spike History")
                .unit("%")
                .sample_interval(interval)
                .curve(LineChartStreamCurve::Step)
                .y_domain(0.0, 100.0)
                .height(px(130.0))
                .series(
                    LineChartStreamSeries::new("CPU")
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

        let live_cores = core_specs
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
                    LineChart::stream(16, cx)
                        .id(format!("line-chart-demo-core-{label}"))
                        .title(label)
                        .unit("%")
                        .sample_interval(interval)
                        .compact()
                        .y_domain(0.0, 100.0)
                        .series(
                            LineChartStreamSeries::new(label)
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
            live_cpu,
            live_step,
            live_cores,
            tick: 41,
            _stream_task,
        }
    }

    fn set_all_paused(&self, paused: bool, cx: &mut Context<Self>) {
        self.live_cpu
            .update(cx, |chart, cx| chart.set_paused(paused, cx));
        self.live_step
            .update(cx, |chart, cx| chart.set_paused(paused, cx));
        for core in &self.live_cores {
            core.update(cx, |chart, cx| chart.set_paused(paused, cx));
        }
    }

    fn push_next_tick(&mut self, cx: &mut Context<Self>) {
        self.tick = self.tick.wrapping_add(1);
        let phase = self.tick as f64 * 0.28;
        let total = (44.0 + phase.sin() * 18.0 + (phase * 1.7).cos() * 9.0).clamp(12.0, 92.0);
        let kernel = (total * 0.30 + (phase * 1.25).sin().abs() * 4.0).clamp(4.0, total);
        self.live_cpu
            .update(cx, |chart, cx| chart.push_frame(&[total, kernel], cx));
        let spike = if self.tick.is_multiple_of(9) {
            (60.0 + (phase * 1.9).sin().abs() * 28.0).clamp(54.0, 92.0)
        } else {
            (18.0 + (phase * 0.9).cos().abs() * 14.0).clamp(10.0, 36.0)
        };
        self.live_step
            .update(cx, |chart, cx| chart.push_sample(0, spike, cx));
        for (idx, core) in self.live_cores.iter().enumerate() {
            let offset = self.tick as f64 * 0.42 + idx as f64 * 0.85;
            let base = if idx < 4 { 48.0 } else { 26.0 };
            let val = (base + offset.sin() * 18.0 + (offset * 1.5).cos() * 7.0).clamp(6.0, 94.0);
            core.update(cx, |chart, cx| chart.push_sample(0, val, cx));
        }
    }
}

impl Render for LineChartDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paused = self.live_cpu.read(cx).is_paused();
        let demo = cx.weak_entity();
        let toggle_demo = demo.clone();

        page(
            "LineChart 折线图",
            "使用 GPUI canvas/path 原生绘制静态多序列趋势与 60fps 实时流式曲线，支持平滑/阶梯插值、悬停自动暂停与浮层数值提示。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "实时流式曲线（LineChart::stream）",
                    "60fps 亚像素连续左滑滚动；鼠标移入图表自动暂停采样并弹出各序列具体数值，移出自动恢复。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(
                            Space::new()
                                .gap_sm()
                                .child(
                                    Button::new(if paused { "恢复采集" } else { "暂停采集" })
                                        .id("line-chart-live-pause-btn")
                                        .primary()
                                        .small()
                                        .on_click(move |_, _, cx| {
                                            if let Some(demo) = toggle_demo.upgrade() {
                                                demo.update(cx, |this, cx| {
                                                    let next = !this.live_cpu.read(cx).is_paused();
                                                    this.set_all_paused(next, cx);
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                )
                                .child(
                                    Button::new("单步采样")
                                        .id("line-chart-live-step-btn")
                                        .small()
                                        .on_click(move |_, _, cx| {
                                            if let Some(demo) = demo.upgrade() {
                                                demo.update(cx, |this, cx| {
                                                    let was_paused =
                                                        this.live_cpu.read(cx).is_paused();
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
                        .child(self.live_cpu.clone())
                        .child(
                            div()
                                .grid()
                                .grid_cols(4)
                                .gap_2()
                                .children(self.live_cores.iter().cloned()),
                        )
                        .child(self.live_step.clone()),
                ))
                .child(section(
                    "基础趋势 + hover tooltip",
                    "展示单条业务指标曲线；鼠标悬停在点位附近会显示最近点 tooltip。",
                    LineChart::new(cpu_series())
                        .id("line-chart-demo-basic")
                        .height(px(380.0))
                        .smooth(true)
                        .area_fill(true)
                        .tooltip_hit_radius(px(16.0)),
                ))
                .child(section(
                    "多序列",
                    "多条曲线共享坐标系和图例。",
                    LineChart::new(multi_series())
                        .id("line-chart-demo-multi")
                        .height(px(420.0))
                        .y_domain(0.0, 100.0)
                        .smooth(true)
                        .area_fill(true),
                ))
                .child(section(
                    "颜色、线宽、平滑与标签",
                    "每个序列都能指定颜色、线条粗细与是否平滑，标签内容也可切换为百分比。",
                    LineChart::new(custom_series())
                        .id("line-chart-demo-custom")
                        .height(px(420.0))
                        .y_domain(0.0, 100.0)
                        .area_fill(true)
                        .value_label_content(ChartValueLabelContent::Percentage)
                        .percentage_decimals(1),
                ))
                .child(section(
                    "每条线独立样式",
                    "每个序列可以分别配置实线、虚线、点线、颜色、粗细和平滑效果；也可关闭 tooltip。",
                    LineChart::new(styled_series())
                        .id("line-chart-demo-styled-lines")
                        .height(px(420.0))
                        .y_domain(0.0, 100.0)
                        .area_fill(false)
                        .point_markers(false)
                        .show_tooltip(false),
                ))
                .child(section(
                    "大数据降采样",
                    "降采样保留首尾和局部峰谷。悬停仍能查看未绘制标记的原始数据点。",
                    LineChart::new(dense_series())
                        .id("line-chart-demo-downsample")
                        .height(px(420.0))
                        .y_domain(0.0, 100.0)
                        .point_markers(false)
                        .area_fill(true)
                        .max_render_points(180),
                ))
                .child(section(
                    "无数据",
                    "空数据自动降级为空状态。",
                    LineChart::new(Vec::<ChartSeries>::new())
                        .id("line-chart-demo-empty")
                        .height(px(280.0)),
                )),
        )
    }
}

pub fn cpu_series() -> Vec<ChartSeries> {
    vec![ChartSeries::new(
        "CPU Usage",
        [
            ChartPoint::new("10:00", 24.0),
            ChartPoint::new("10:05", 36.0),
            ChartPoint::new("10:10", 32.0),
            ChartPoint::new("10:15", 52.0),
            ChartPoint::new("10:20", 46.0),
            ChartPoint::new("10:25", 64.0),
        ],
    )]
}

pub fn custom_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new(
            "CPU",
            [
                ChartPoint::new("Mon", 25.0),
                ChartPoint::new("Tue", 38.0),
                ChartPoint::new("Wed", 42.0),
                ChartPoint::new("Thu", 58.0),
                ChartPoint::new("Fri", 49.0),
            ],
        )
        .stroke_color(blue())
        .fill_color(blue().opacity(0.22))
        .stroke_width(px(3.2))
        .smooth(true),
        ChartSeries::new(
            "Memory",
            [
                ChartPoint::new("Mon", 48.0),
                ChartPoint::new("Tue", 52.0),
                ChartPoint::new("Wed", 57.0),
                ChartPoint::new("Thu", 63.0),
                ChartPoint::new("Fri", 66.0),
            ],
        )
        .stroke_color(green())
        .fill_color(green().opacity(0.18))
        .stroke_width(px(2.4))
        .smooth(false),
    ]
}

pub fn styled_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new(
            "Solid Smooth",
            [
                ChartPoint::new("Mon", 32.0),
                ChartPoint::new("Tue", 44.0),
                ChartPoint::new("Wed", 38.0),
                ChartPoint::new("Thu", 70.0),
                ChartPoint::new("Fri", 62.0),
            ],
        )
        .stroke_color(blue())
        .stroke_width(px(3.2))
        .line_style(ChartLineStyle::Solid)
        .smooth(true),
        ChartSeries::new(
            "Dashed",
            [
                ChartPoint::new("Mon", 22.0),
                ChartPoint::new("Tue", 35.0),
                ChartPoint::new("Wed", 52.0),
                ChartPoint::new("Thu", 58.0),
                ChartPoint::new("Fri", 76.0),
            ],
        )
        .stroke_color(green())
        .stroke_width(px(2.6))
        .dashed()
        .smooth(false),
        ChartSeries::new(
            "Dotted",
            [
                ChartPoint::new("Mon", 60.0),
                ChartPoint::new("Tue", 54.0),
                ChartPoint::new("Wed", 49.0),
                ChartPoint::new("Thu", 45.0),
                ChartPoint::new("Fri", 39.0),
            ],
        )
        .stroke_color(gpui::red())
        .stroke_width(px(2.8))
        .dotted()
        .smooth(true),
    ]
}

pub fn dense_series() -> Vec<ChartSeries> {
    vec![ChartSeries::new(
        "Latency",
        (0..2_000).map(|index| {
            let wave = ((index as f64) / 24.0).sin() * 18.0;
            let spike = if index % 240 == 0 { 32.0 } else { 0.0 };
            ChartPoint::new(format!("T{index}"), 48.0 + wave + spike)
        }),
    )]
}

pub fn multi_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new(
            "CPU",
            [
                ChartPoint::new("Mon", 25.0),
                ChartPoint::new("Tue", 38.0),
                ChartPoint::new("Wed", 42.0),
                ChartPoint::new("Thu", 58.0),
                ChartPoint::new("Fri", 49.0),
                ChartPoint::new("Sat", 72.0),
                ChartPoint::new("Sun", 61.0),
            ],
        ),
        ChartSeries::new(
            "Memory",
            [
                ChartPoint::new("Mon", 48.0),
                ChartPoint::new("Tue", 52.0),
                ChartPoint::new("Wed", 57.0),
                ChartPoint::new("Thu", 63.0),
                ChartPoint::new("Fri", 66.0),
                ChartPoint::new("Sat", 69.0),
                ChartPoint::new("Sun", 74.0),
            ],
        ),
    ]
}
