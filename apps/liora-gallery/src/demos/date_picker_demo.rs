use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::{DatePicker, DateValue, Space, Text};

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| DatePickerDemo::new(cx)).into()
}

struct DatePickerDemo {
    basic: Entity<DatePicker>,
    formatted: Entity<DatePicker>,
    date_range: Entity<DatePicker>,
    completed_ranges: usize,
    month: Entity<DatePicker>,
    month_range: Entity<DatePicker>,
    year: Entity<DatePicker>,
    year_range: Entity<DatePicker>,
    disabled: Entity<DatePicker>,
}

impl DatePickerDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let demo = cx.weak_entity();
        let basic_demo = demo.clone();
        let basic = cx.new(|_| {
            DatePicker::new().width_md().on_change(move |_, _, cx| {
                // Refresh the demo's value label only when a single date is committed.
                let _ = basic_demo.update(cx, |_, cx| cx.notify());
            })
        });
        Self {
            basic,
            formatted: cx.new(|_| {
                DatePicker::new()
                    .value(DateValue::new(2026, 5, 8).expect("valid date"))
                    .format("YYYY年M月D日")
                    .close_on_click_outside(false)
                    .close_on_escape(false)
                    .width_md()
            }),
            date_range: cx.new(|_| {
                DatePicker::new()
                    .date_range()
                    .range(
                        DateValue::new(2026, 12, 29).expect("valid date"),
                        DateValue::new(2027, 1, 2).expect("valid date"),
                    )
                    .width_lg()
                    .on_range_change(move |start, end, _, cx| {
                        // Count completed intervals separately from first endpoint notifications.
                        if start.is_some() && end.is_some() {
                            let _ = demo.update(cx, |demo, cx| {
                                demo.completed_ranges += 1;
                                cx.notify();
                            });
                        }
                    })
            }),
            completed_ranges: 0,
            month: cx.new(|_| {
                DatePicker::new()
                    .month()
                    .value(DateValue::new(2026, 5, 1).expect("valid date"))
                    .width_md()
            }),
            month_range: cx.new(|_| {
                DatePicker::new()
                    .month_range()
                    .range(
                        DateValue::new(2026, 3, 1).expect("valid date"),
                        DateValue::new(2026, 9, 1).expect("valid date"),
                    )
                    .width_lg()
            }),
            year: cx.new(|_| {
                DatePicker::new()
                    .year()
                    .value(DateValue::new(2026, 1, 1).expect("valid date"))
                    .width_md()
            }),
            year_range: cx.new(|_| {
                DatePicker::new()
                    .year_range()
                    .range(
                        DateValue::new(2024, 1, 1).expect("valid date"),
                        DateValue::new(2028, 1, 1).expect("valid date"),
                    )
                    .format("YYYY年")
                    .width_lg()
            }),
            disabled: cx.new(|_| DatePicker::new().disabled(true).width_md()),
        }
    }
}

impl Render for DatePickerDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected_text = self
            .basic
            .read(cx)
            .value_ref()
            .map(|value| value.format())
            .unwrap_or_else(|| "尚未选择".to_string());

        page(
            "DatePicker 日期选择器",
            "六种模式均支持 Enter/Space 打开和提交、方向键移动及 Tab 离开；范围分两次提交，支持自定义展示格式与公元 0 年及负年份。原生辅助技术验证尚未完成。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "基础用法",
                    "方向键移动日期，Page Up / Page Down 翻月，Escape 取消尚未提交的移动。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(self.basic.clone())
                        .child(Text::new(format!("当前选择：{}", selected_text))),
                ))
                .child(section(
                    "自定义展示格式",
                    "使用中文格式展示已选日期，并禁用点击外部/ESC 自动关闭。",
                    self.formatted.clone(),
                ))
                .child(section(
                    "日期范围",
                    "从 12 月跨到 1 月。两端都选定后，完整区间计数增加一次。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(self.date_range.clone())
                        .child(Text::new(format!(
                            "完整区间提交：{}",
                            self.completed_ranges
                        ))),
                ))
                .child(section("月份选择", "按月粒度选择。", self.month.clone()))
                .child(section(
                    "月份范围",
                    "选择月份区间。",
                    self.month_range.clone(),
                ))
                .child(section("年份选择", "按年粒度选择。", self.year.clone()))
                .child(section(
                    "年份范围",
                    "选择年份区间。",
                    self.year_range.clone(),
                ))
                .child(section(
                    "禁用状态",
                    "禁用后不可打开面板。",
                    self.disabled.clone(),
                )),
        )
    }
}
