use gpui::{AnyView, App, Context, Render, Window, prelude::*};
use liora_components::{Button, Drawer, DrawerPlacement, Space, Text};
use liora_icons_lucide::IconName;

use liora_components::layout_helpers::{page, section};

// Compile the same sheet actions that the Docs page displays.
#[path = "../../../liora-docs/content/snippets/drawer/sheet_placements.rs"]
pub mod sheet_placements;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|_| DrawerDemo).into()
}

struct DrawerDemo;

impl Render for DrawerDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Drawer 抽屉",
            "屏幕边缘滑出的浮层面板。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "Placements 四方向",
                    "从对应边缘滑入。按 Esc 关闭后可立即打开另一侧。",
                    Space::new()
                        .gap_lg()
                        .wrap()
                        .child(Button::new("Right Drawer").primary().on_click(|_, _, cx| {
                            drawer("Right Drawer", DrawerPlacement::Right).show(cx);
                        }))
                        .child(Button::new("Left Drawer").on_click(|_, _, cx| {
                            drawer("Left Drawer", DrawerPlacement::Left).show(cx);
                        }))
                        .child(Button::new("Top Drawer").on_click(|_, _, cx| {
                            drawer("Top Drawer", DrawerPlacement::Top)
                                .height_sm()
                                .show(cx);
                        }))
                        .child(Button::new("Bottom Drawer").on_click(|_, _, cx| {
                            drawer("Bottom Drawer", DrawerPlacement::Bottom)
                                .height_sm()
                                .show(cx);
                        })),
                ))
                .child(section(
                    "Size 尺寸",
                    "可配置宽度或高度。",
                    Space::new()
                        .gap_lg()
                        .wrap()
                        .child(Button::new("Wide Drawer").on_click(|_, _, cx| {
                            drawer("Wide Drawer", DrawerPlacement::Right)
                                .width_lg()
                                .show(cx);
                        }))
                        .child(Button::new("Tall Top Drawer").on_click(|_, _, cx| {
                            drawer("Tall Top Drawer", DrawerPlacement::Top)
                                .height_lg()
                                .show(cx);
                        })),
                ))
                .child(section(
                    "Sheet-style 轻量面板",
                    "短流程不需要单独 Sheet 控件；使用 Drawer::sheet() 获得更轻的默认尺寸。",
                    sheet_placements::drawer_sheet_buttons().child(
                        Button::new("Blocking review")
                            .icon_start(IconName::ShieldCheck)
                            .on_click(|_, _, cx| {
                                const REVIEW_ID: &str = "gallery-blocking-review";
                                Drawer::sheet()
                                    .id(REVIEW_ID)
                                    .title("Blocking review")
                                    .width_lg()
                                    .close_on_click_outside(false)
                                    .close_on_escape(false)
                                    .content_view(|_| {
                                        Space::new()
                                            .vertical()
                                            .gap_lg()
                                            .child(Text::new("Explicit close only").bold())
                                            .child(Text::new(
                                                "Cancel or apply to close this panel.",
                                            ))
                                            .child(
                                                Space::new()
                                                    .gap_sm()
                                                    .child(Button::new("Cancel").on_click(
                                                        |_, _, cx| Drawer::close_id(REVIEW_ID, cx),
                                                    ))
                                                    .child(
                                                        Button::new("Apply").primary().on_click(
                                                            |_, _, cx| {
                                                                Drawer::close_id(REVIEW_ID, cx)
                                                            },
                                                        ),
                                                    ),
                                            )
                                    })
                                    .show(cx);
                            }),
                    ),
                ))
                .child(section(
                    "Close strategy 关闭策略",
                    "可禁用遮罩和 ESC 关闭，改由业务按钮手动关闭。",
                    Space::new().gap_lg().wrap().child(
                        Button::new("Manual Close Only")
                            .warning()
                            .on_click(|_, _, cx| {
                                Drawer::new()
                                    .title("Manual close drawer")
                                    .close_on_click_outside(false)
                                    .close_on_escape(false)
                                    .content(|_, _| {
                                        Space::new()
                                            .vertical()
                                            .gap_lg()
                                            .child(Text::new("点击遮罩和按 ESC 都不会关闭。"))
                                            .child(Button::new("Open Child Drawer").on_click(
                                                |_, _, cx| {
                                                    Drawer::new()
                                                        .title("Child drawer")
                                                        .left()
                                                        .close_on_click_outside(false)
                                                        .close_on_escape(false)
                                                        .content(|_, _| {
                                                            Button::new("Close Child Drawer")
                                                                .on_click(|_, _, cx| {
                                                                    Drawer::close(cx)
                                                                })
                                                        })
                                                        .show(cx);
                                                },
                                            ))
                                            .child(
                                                Button::new("Close Drawer")
                                                    .primary()
                                                    .on_click(|_, _, cx| Drawer::close(cx)),
                                            )
                                    })
                                    .show(cx);
                            }),
                    ),
                )),
        )
    }
}

fn drawer(title: &'static str, placement: DrawerPlacement) -> Drawer {
    Drawer::new()
        .title(title)
        .placement(placement)
        .content(move |_, _| {
            Space::new()
                .vertical()
                .gap_lg()
                .child(Text::new(format!("This is a {:?} drawer.", placement)))
                .child(
                    Button::new("Close")
                        .primary()
                        .on_click(|_, _, cx| Drawer::close(cx)),
                )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext, px, size};

    struct SheetPage;

    impl Render for SheetPage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            liora_core::render_active_drawer_in_window(window, cx);
            liora_components::AppWindowFrame::new(
                "Sheets",
                gpui::div()
                    .size_full()
                    .child(sheet_placements::drawer_sheet_buttons())
                    .child(liora_components::PortalLayer),
            )
        }
    }

    #[test]
    fn sheet_actions_close_their_own_panel_even_if_another_opens() {
        for (action, key) in [("cancel", "enter"), ("apply", "space")] {
            let mut app = TestAppContext::single();
            app.update(|cx| {
                liora_components::init_liora(cx);
                cx.set_reduce_motion(true);
            });
            let handle = app.open_window(size(px(960.), px(600.)), |_, _| SheetPage);
            let mut visual = VisualTestContext::from_window(handle.into(), &app);
            visual.update(|window, cx| {
                window.draw(cx);
                window.focus_next(cx);
                window.draw(cx);
            });
            visual.simulate_keystrokes("enter");
            visual.update(|window, cx| {
                window.draw(cx);
                assert_eq!(cx.global::<liora_core::ActiveDrawer>().0.len(), 1);
            });
            // Traverse the remaining triggers and the title close button to Cancel.
            visual.simulate_keystrokes("tab tab tab tab tab");
            if action == "apply" {
                visual.simulate_keystrokes("tab");
            }
            visual.update(|window, cx| {
                Drawer::new().id("other").left().show(cx);
                window.draw(cx);
            });
            visual.simulate_keystrokes(key);
            visual.update(|window, cx| {
                window.draw(cx);
                let stack = &cx.global::<liora_core::ActiveDrawer>().0;
                assert_eq!(stack.len(), 1, "{action}");
                assert_eq!(stack[0].id.as_ref(), "other");
            });
            app.quit();
        }
    }
}
