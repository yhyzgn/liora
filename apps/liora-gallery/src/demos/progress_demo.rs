use gpui::{AnyView, App, Context, FontWeight, Render, Window, prelude::*};
use liora_components::{Button, Progress, ProgressStatus, Space, Text};

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| ProgressDemo {
        stage: Stage::Scanning,
    })
    .into()
}

struct ProgressDemo {
    stage: Stage,
}

// Both indicators observe the same job, including failures before completion.
#[derive(Clone, Copy)]
enum Stage {
    Scanning,
    Copying,
    Failed,
    Complete,
}

impl Stage {
    fn indicator(self) -> Progress {
        match self {
            Self::Scanning => Progress::indeterminate(),
            Self::Copying => Progress::new(64.),
            Self::Failed => Progress::new(64.).status(ProgressStatus::Exception),
            Self::Complete => Progress::new(100.).status(ProgressStatus::Success),
        }
    }
}

impl Render for ProgressDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.global::<liora_core::Config>().theme;
        let (description, action, next) = match self.stage {
            Stage::Scanning => ("正在统计文件", "开始复制", Stage::Copying),
            Stage::Copying => ("正在复制文件", "模拟失败", Stage::Failed),
            Stage::Failed => ("复制失败，进度已保留", "重试完成", Stage::Complete),
            Stage::Complete => ("已复制全部文件", "重新统计", Stage::Scanning),
        };

        page(
            "Progress 进度条",
            "展示操作进度，支持条状、环状、动画、状态、渐变和中心文本自定义。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "文件复制",
                    "总量未知时显示移动片段，确认总量后显示百分比。失败或完成时停止动画。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(
                            Space::new()
                                .wrap()
                                .gap_lg()
                                .child(Button::new(action).id("progress-step").on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.stage = next;
                                        cx.notify();
                                    }),
                                ))
                                .child(Text::new(description)),
                        )
                        .child(self.stage.indicator())
                        .child(
                            self.stage
                                .indicator()
                                .circle()
                                .circle_size(76.)
                                .text_size(16.),
                        ),
                ))
                .child(section(
                    "基础用法",
                    "条状进度默认带进入动画，用于展示任务完成度。",
                    progress_stack(vec![
                        Progress::new(0.0),
                        Progress::new(30.0),
                        Progress::new(50.0),
                        Progress::new(100.0).status(ProgressStatus::Success),
                    ]),
                ))
                .child(section(
                    "百分比内显",
                    "可将百分比放入进度条内部，也可以居中显示。",
                    progress_stack(vec![
                        Progress::new(15.0).thick().text_inside(true),
                        Progress::new(70.0).thick().text_inside(true),
                        Progress::new(70.0).thick().text_inside_centered(),
                        Progress::new(100.0)
                            .thick()
                            .text_inside(true)
                            .status(ProgressStatus::Success),
                    ]),
                ))
                .child(section(
                    "不同状态",
                    "通过状态表达成功、警告和异常。",
                    progress_stack(vec![
                        Progress::new(30.0),
                        Progress::new(50.0).status(ProgressStatus::Warning),
                        Progress::new(70.0).status(ProgressStatus::Exception),
                        Progress::new(100.0).status(ProgressStatus::Success),
                    ]),
                ))
                .child(section(
                    "自定义颜色",
                    "支持单色和多色渐变，也可以关闭动画用于静态指标。",
                    progress_stack(vec![
                        Progress::new(50.0).primary(),
                        Progress::new(75.0).gradient(vec![
                            theme.success.base,
                            theme.warning.base,
                            theme.danger.base,
                            theme.primary.base,
                        ]),
                        Progress::new(64.0)
                            .color(theme.info.base)
                            .track_color(theme.neutral.hover)
                            .animated(false),
                        Progress::new(100.0)
                            .gradient(vec![theme.primary.base, theme.success.base])
                            .complete_color(theme.success.base)
                            .text("Complete"),
                    ]),
                ))
                .child(section(
                    "环状进度条",
                    "环状进度条使用原生 GPUI Path 绘制，支持状态色和进入动画。",
                    Space::new().gap_lg().wrap().children(vec![
                        Progress::new(32.0).circle(),
                        Progress::new(58.0).circle().status(ProgressStatus::Warning),
                        Progress::new(76.0)
                            .circle()
                            .status(ProgressStatus::Exception),
                        Progress::new(100.0)
                            .circle()
                            .status(ProgressStatus::Success),
                    ]),
                ))
                .child(section(
                    "环形渐变与完成色",
                    "环形进度同样支持渐变，完成时可以指定最终颜色，中间文本和内圆背景都可定制。",
                    Space::new().gap_lg().wrap().children(vec![
                        Progress::new(100.0)
                            .circle()
                            .circle_size(148.0)
                            .ring_width(12.0)
                            .ring_color(theme.neutral.hover)
                            .gradient(vec![theme.primary.base, theme.success.base])
                            .complete_color(theme.success.base)
                            .inner_color(theme.neutral.card)
                            .center_text("Done")
                            .text_size(22.0)
                            .text_color(theme.success.base),
                        Progress::new(86.0)
                            .circle()
                            .circle_size(148.0)
                            .ring_width(12.0)
                            .ring_color(theme.neutral.hover)
                            .progress_color(theme.primary.base)
                            .inner_color(theme.neutral.card)
                            .center_text("Deploy")
                            .text_size(22.0)
                            .text_color(theme.primary.base),
                        Progress::new(42.0)
                            .circle()
                            .circle_size(132.0)
                            .ring_width(10.0)
                            .ring_color(theme.success.hover.opacity(0.24))
                            .progress_color(theme.success.base)
                            .inner_color(theme.success.base.opacity(0.10))
                            .center_text("Inner BG")
                            .text_size(16.0)
                            .text_weight(FontWeight::NORMAL),
                        Progress::new(68.0)
                            .circle()
                            .circle_size(132.0)
                            .ring_width(14.0)
                            .ring_color(theme.warning.hover.opacity(0.28))
                            .progress_color(theme.warning.base)
                            .inner_color(theme.neutral.card.opacity(0.78))
                            .center_text("CPU")
                            .text_size(18.0)
                            .text_color(theme.warning.base)
                            .animated(false),
                    ]),
                ))
                .child(section(
                    "Dashboard Gauge & Thresholds",
                    "270° 开放弧形仪表盘，支持阈值分段自动着色与副标题读数。",
                    Space::new().wrap().gap_lg().children(vec![
                        Progress::new(41.0)
                            .dashboard()
                            .circle_size(124.0)
                            .thresholds([
                                (0.0, theme.success.base),
                                (60.0, theme.warning.base),
                                (85.0, theme.danger.base),
                            ])
                            .subtitle("CPU · 3.94 GHz")
                            .animated(false),
                        Progress::new(72.0)
                            .dashboard()
                            .circle_size(124.0)
                            .thresholds([
                                (0.0, theme.success.base),
                                (60.0, theme.warning.base),
                                (85.0, theme.danger.base),
                            ])
                            .center_text("75 °C")
                            .subtitle("Package Temp")
                            .animated(false),
                        Progress::new(91.0)
                            .dashboard()
                            .circle_size(124.0)
                            .thresholds([
                                (0.0, theme.success.base),
                                (60.0, theme.warning.base),
                                (85.0, theme.danger.base),
                            ])
                            .subtitle("Memory Pressure")
                            .animated(false),
                    ]),
                )),
        )
    }
}

fn progress_stack(items: Vec<Progress>) -> impl IntoElement {
    Space::new().vertical().gap_md().children(items)
}
