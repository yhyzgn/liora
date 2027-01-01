use gpui::{AnyView, App, Context, Render, Window, div, prelude::*, px};
use liora_components::{Button, ButtonVariant, Card, Empty, Text};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| EmptyDemo { filtered: true }).into()
}

struct EmptyDemo {
    filtered: bool,
}

impl Render for EmptyDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Keep the action mounted outside the branch that swaps results. Its
        // focus path survives the change even when the card height changes.
        let action = Button::new(if self.filtered {
            "清除筛选"
        } else {
            "恢复筛选"
        })
        .variant(ButtonVariant::Primary)
        .id("empty-filter")
        .on_click(cx.listener(|demo, _, _, cx| {
            demo.filtered = !demo.filtered;
            cx.notify();
        }));
        #[cfg(test)]
        let action = div().debug_selector(|| "empty-filter".into()).child(action);
        let results = div()
            .flex()
            .flex_col()
            .items_center()
            .pb_3()
            .child(if self.filtered {
                Empty::new()
                    .description("没有符合条件的文档，请清除筛选后再试。")
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .py_4()
                    .child(Text::new("项目计划"))
                    .child(Text::new("会议记录"))
                    .into_any_element()
            })
            .child(action)
            .into_any_element();

        page(
            "Empty 空状态",
            "说明当前为什么没有内容，并提供下一步操作。",
            div().flex().flex_wrap().items_start().gap_4().children(
                [
                    ("搜索结果", "清除筛选以显示文档。", results),
                    (
                        "基础用法",
                        "使用默认图标和文案。",
                        Empty::new().into_any_element(),
                    ),
                    (
                        "自定义描述",
                        "说明列表何时会有内容。",
                        Empty::new()
                            .description("还没有收藏。点击文档旁的星标即可添加。")
                            .into_any_element(),
                    ),
                    (
                        "自定义图片",
                        "使用自定义搜索图标。",
                        Empty::new()
                            .image(Icon::new(IconName::Search).size(px(48.)))
                            .description("没有找到相关内容")
                            .into_any_element(),
                    ),
                ]
                .map(|(title, hint, body)| {
                    div().w(px(216.)).max_w_full().min_w(px(0.)).child(section(
                        title,
                        hint,
                        Card::new(body).id(title).no_shadow().full_width(),
                    ))
                }),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn filter_action_keeps_keyboard_focus_after_the_result_changes(cx: &mut gpui::TestAppContext) {
        cx.update(liora_components::init_liora);
        let handle = cx.open_window(gpui::size(px(840.), px(900.)), |_, _| EmptyDemo {
            filtered: true,
        });
        let mut visual = gpui::VisualTestContext::from_window(handle.into(), cx);
        visual.update(|window, cx| window.draw(cx));
        let button = visual.debug_bounds("empty-filter").unwrap();
        visual.simulate_mouse_move(button.center(), None, Default::default());
        visual.simulate_click(button.center(), Default::default());
        assert!(!handle.update(cx, |host, _, _| host.filtered).unwrap());
        visual.update(|window, cx| window.draw(cx));
        // The query changes the body and moves the action on the screen.
        // A keyboard follow-up must still reach the same filter control.
        for (key, expected) in [("space", true), ("enter", false)] {
            visual.simulate_keystrokes(key);
            visual.update(|window, cx| window.draw(cx));
            assert_eq!(
                handle.update(cx, |host, _, _| host.filtered).unwrap(),
                expected,
                "{key}"
            );
        }
    }
}
