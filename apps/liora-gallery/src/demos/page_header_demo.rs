use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{Button, ButtonVariant, Card, PageHeader, Row, Space, Text};

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| PageHeaderDemo).into()
}

struct PageHeaderDemo;

impl Render for PageHeaderDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "PageHeader 页头",
            "位于页面顶部，用于标识页面内容并提供相关的操作。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "基础用法",
                    "只有标题与返回入口。",
                    PageHeader::new("详情页面").on_back(|_, _| println!("Back Clicked")),
                ))
                .child(section(
                    "有副标题及操作区",
                    "标题右侧可以放置操作按钮。",
                    PageHeader::new("详情页面")
                        .sub_title("子标题")
                        .on_back(|_, _| println!("Back Clicked"))
                        .extra(|_, _| {
                            Space::new()
                                .gap_sm()
                                .child(Button::new("编辑"))
                                .child(Button::new("主要操作").variant(ButtonVariant::Primary))
                                .into_any_element()
                        }),
                ))
                .child(section(
                    "完整案例",
                    "包含页头内容与页脚区域。",
                    Card::new(
                        PageHeader::new("详情页面")
                            .sub_title("子标题")
                            .on_back(|_, _| println!("Back Clicked"))
                            .extra(|_, _| {
                                Space::new()
                                    .gap_sm()
                                    .child(Button::new("刷新"))
                                    .child(Button::new("提交").variant(ButtonVariant::Primary))
                                    .into_any_element()
                            })
                            .content(|_, _| {
                                Row::new()
                                    .child(
                                        Space::new()
                                            .vertical()
                                            .gap_xs()
                                            .child(Text::new("创建人"))
                                            .child(Text::new("张三").bold()),
                                    )
                                    .child(
                                        Space::new()
                                            .vertical()
                                            .gap_xs()
                                            .child(Text::new("创建时间"))
                                            .child(Text::new("2026-05-06").bold()),
                                    )
                                    .into_any_element()
                            })
                            .footer(|_, _| Text::new("页脚内容区域").into_any_element()),
                    )
                    .no_shadow(),
                )),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_header_gallery_back_keeps_focus_through_dispatched_traversal()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle = app.add_window(|_, _| PageHeaderDemo);
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.simulate_resize(gpui::size(gpui::px(1200.0), gpui::px(1600.0)));
        window.update(|window, cx| window.draw(cx).clear(cx));
        let back = window
            .debug_bounds("page-header-back")
            .ok_or("Gallery Back bounds")?;
        window.simulate_click(back.center(), gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx).clear(cx));
        let focus = window.update(|window, cx| window.focused(cx));
        assert!(
            focus.is_some(),
            "pointer focuses the actual Gallery Back control"
        );
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_ne!(window.update(|window, cx| window.focused(cx)), focus);
        window.simulate_keystrokes("shift-tab");
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(window.update(|window, cx| window.focused(cx)), focus);
        for key in ["enter", "space"] {
            window.simulate_keystrokes(key);
            window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
                let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
                window.dispatch_event(
                    gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                    cx,
                );
                window.draw(cx).clear(cx);
                Ok(())
            })?;
        }
        assert_eq!(window.debug_bounds("page-header-back"), Some(back));
        app.quit();
        Ok(())
    }
}
