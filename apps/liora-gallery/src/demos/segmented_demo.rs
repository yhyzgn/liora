mod toolbar;

use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::{Button, Segmented, SegmentedOption, Space};

use liora_components::layout_helpers::section;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| SegmentedDemo {
        toolbar: cx.new(toolbar::Toolbar::new),
        basic: cx.new(|_| {
            Segmented::new(vec![
                SegmentedOption::new("Daily", "daily"),
                SegmentedOption::new("Weekly", "weekly"),
                SegmentedOption::new("Monthly", "monthly"),
                SegmentedOption::new("Quarterly", "quarterly"),
                SegmentedOption::new("Yearly", "yearly"),
            ])
            .id("segmented-demo-basic")
            .on_change(|val, _, _| println!("Selected: {}", val))
        }),
        disabled: cx.new(|_| {
            Segmented::new(vec![
                SegmentedOption::new("Map", "Map"),
                SegmentedOption::new("Transit", "Transit"),
                SegmentedOption::new("Satellite", "Satellite").disabled(true),
            ])
            .id("segmented-demo-disabled")
            .value("Map")
            .on_change(|val, _, _| println!("Selected: {}", val))
        }),
        block: cx.new(|_| {
            Segmented::new(vec![
                SegmentedOption::new("123", "123"),
                SegmentedOption::new("456", "456"),
                SegmentedOption::new("long-text-option", "long"),
            ])
            .id("segmented-demo-block")
            .block(true)
            .on_change(|val, _, _| println!("Selected: {}", val))
        }),
    })
    .into()
}

struct SegmentedDemo {
    // The composed example owns its controls independently of the basic examples.
    toolbar: Entity<toolbar::Toolbar>,
    basic: Entity<Segmented>,
    disabled: Entity<Segmented>,
    block: Entity<Segmented>,
}

impl Render for SegmentedDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // Reset the retained control without generating a user selection event.
        let basic = self.basic.clone();
        Space::new()
            .vertical()
            .gap_xl()
            .child(self.toolbar.clone())
            .child(section(
                "基础用法",
                "选择时间范围，或恢复为 Daily。恢复操作不会触发 on_change。",
                Space::new()
                    .align_center()
                    .wrap()
                    .gap_md()
                    .child(self.basic.clone())
                    .child(
                        Button::new("恢复默认")
                            .id("segmented-demo-reset")
                            .text()
                            .small()
                            .on_click(move |_, _, cx| {
                                basic.update(cx, |group, cx| group.set_value("daily", cx));
                            }),
                    ),
            ))
            .child(section(
                "不可用状态",
                "禁用指定选项。",
                self.disabled.clone(),
            ))
            .child(section(
                "Block 模式",
                "撑满父容器宽度。",
                self.block.clone(),
            ))
    }
}
