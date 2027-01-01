use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::{Space, TimePicker};

use liora_components::layout_helpers::{page, section};

#[path = "../../../liora-docs/content/snippets/time_picker/basic.rs"]
mod basic_example;
#[path = "../../../liora-docs/content/snippets/time_picker/disabled.rs"]
mod disabled_example;
#[path = "../../../liora-docs/content/snippets/time_picker/formatted.rs"]
mod formatted_example;
#[path = "../../../liora-docs/content/snippets/time_picker/no_seconds.rs"]
mod no_seconds_example;
#[path = "../../../liora-docs/content/snippets/time_picker/stepped.rs"]
mod stepped_example;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| TimePickerDemo::new(cx)).into()
}

struct TimePickerDemo {
    basic: Entity<basic_example::BasicTimePickerDemo>,
    formatted: Entity<TimePicker>,
    stepped: Entity<TimePicker>,
    no_seconds: Entity<TimePicker>,
    disabled: Entity<TimePicker>,
}

impl TimePickerDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            basic: basic_example::basic_time_picker_demo(cx),
            formatted: cx.new(|_| formatted_example::formatted_time_picker()),
            stepped: cx.new(|_| stepped_example::stepped_time_picker()),
            no_seconds: cx.new(|_| no_seconds_example::no_seconds_time_picker()),
            disabled: cx.new(|_| disabled_example::disabled_time_picker()),
        }
    }
}

impl Render for TimePickerDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "TimePicker 时间选择器",
            "用于选择固定步进时间，支持自定义展示格式、隐藏秒、禁用状态和变更回调。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "基础用法",
                    "鼠标在同一选项内按下并释放才提交，拖出释放可取消。键盘预览后确认，回调更新下方当前选择。",
                    self.basic.clone(),
                ))
                .child(section(
                    "自定义展示格式",
                    "使用中文格式展示已选时间，并禁用点击外部/ESC 自动关闭。",
                    self.formatted.clone(),
                ))
                .child(section(
                    "固定步进",
                    "分钟和秒按固定步进展示。",
                    self.stepped.clone(),
                ))
                .child(section(
                    "隐藏秒",
                    // This lower example lets users try placement near the window edge.
                    "仅选择小时和分钟。若下方空间不足且上方空间更多，面板会向上展开。",
                    self.no_seconds.clone(),
                ))
                .child(section(
                    "禁用状态",
                    "禁用后不可打开面板。",
                    self.disabled.clone(),
                )),
        )
    }
}
