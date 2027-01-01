use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section};
use liora_components::{Card, Space};

#[path = "../../../liora-docs/content/snippets/calendar/events.rs"]
mod calendar_events_example;
#[path = "../../../liora-docs/content/snippets/calendar/range.rs"]
mod calendar_range_example;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| CalendarDemo).into()
}

struct CalendarDemo;

impl Render for CalendarDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Calendar 日历",
            "月视图日历，支持选中日期、范围、高亮事件和禁用日期。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "事件日历",
                    "示例将今天固定为 6 月 16 日。短线标记今天，边框表示选中，下方列出事件。",
                    Card::new(calendar_events_example::events_calendar()),
                ))
                .child(section(
                    "范围与禁用日期",
                    "示例将今天固定为 6 月 21 日。6、7、21 日禁用，仍可查看事件。点击 30 日查看选择反馈。",
                    Card::new(calendar_range_example::range_calendar()),
                )),
        )
    }
}
