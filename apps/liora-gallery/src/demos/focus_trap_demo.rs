use gpui::{AnyView, App, Context, Entity, Focusable, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section, showcase_card, showcase_card_wide};
use liora_components::{Button, Card, FocusTrap, Input, Space, Tag, Text};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| FocusTrapDemo {
        enabled: true,
        focused_index: 0,
        primary_input: cx.new(|cx| Input::new("", cx).placeholder("Primary preview field")),
        secondary_input: cx.new(|cx| Input::new("", cx).placeholder("Secondary preview field")),
    })
    .into()
}

struct FocusTrapDemo {
    enabled: bool,
    focused_index: usize,
    primary_input: Entity<Input>,
    secondary_input: Entity<Input>,
}

impl FocusTrapDemo {
    fn policy(&self) -> FocusTrap {
        if self.enabled {
            FocusTrap::new()
        } else {
            FocusTrap::new().disabled()
        }
    }

    fn active_field(&self) -> Entity<Input> {
        if self.focused_index % 2 == 0 {
            self.primary_input.clone()
        } else {
            self.secondary_input.clone()
        }
    }
}

impl Render for FocusTrapDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let policy = self.policy();
        let view = cx.entity().clone();
        let prev_view = view.clone();
        let next_view = view.clone();
        let toggle_view = view.clone();

        page(
            "FocusTrap 焦点策略",
            "FocusTrap 仅保存焦点策略标志，不自动约束焦点；下方按钮手动切换两个输入框，不演示 Tab 锁定或关闭后的焦点恢复。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "Trap preview",
                    "启用策略时，Previous/Next 手动循环选择字段；禁用时保留当前选择。Tab / Shift+Tab 仍使用正常焦点顺序。",
                    showcase_card_wide(
                        "Trap preview",
                        "These buttons move focus manually; the policy value does not install a focus trap.",
                        Space::new()
                            .vertical()
                            .gap_lg()
                            .child(
                                Space::new()
                                    .wrap()
                                    .gap_sm()
                                    .child(policy_badge("enabled", policy.enabled))
                                    .child(policy_badge("restore focus", policy.restore_focus))
                                    .child(policy_badge("escape closes", policy.close_on_escape)),
                            )
                            .child(
                                Card::new(
                                    Space::new()
                                        .vertical()
                                        .gap_md()
                                        .child(Text::new(format!(
                                            "Selected preview target: {}",
                                            if self.focused_index % 2 == 0 {
                                                "Primary field"
                                            } else {
                                                "Secondary field"
                                            }
                                        )))
                                        .child(self.primary_input.clone())
                                        .child(self.secondary_input.clone()),
                                )
                                .no_shadow(),
                            )
                            .child(
                                Space::new()
                                    .wrap()
                                    .gap_sm()
                                    .child(Button::new("Focus previous").on_click(
                                        move |_, window, cx| {
                                            focus_relative(&prev_view, -1, window, cx);
                                        },
                                    ))
                                    .child(Button::new("Focus next").primary().on_click(
                                        move |_, window, cx| {
                                            focus_relative(&next_view, 1, window, cx);
                                        },
                                    ))
                                    .child(Button::new(if self.enabled {
                                        "Disable policy"
                                    } else {
                                        "Enable policy"
                                    })
                                    .secondary()
                                    .on_click(move |_, window, cx| {
                                        let target = toggle_view.update(cx, |this, cx| {
                                            this.enabled = !this.enabled;
                                            cx.notify();
                                            this.active_field()
                                        });
                                        target.read(cx).focus_handle(cx).focus(window, cx);
                                    })),
                            ),
                    ),
                ))
                .child(section(
                    "策略对象",
                    "这些标志仅表示策略意图；嵌套所有权、键盘约束、销毁清理与 opener 焦点恢复需要使用方另行实现。",
                    Space::new()
                        .wrap()
                        .gap_lg()
                        .child(policy_card("Default modal", FocusTrap::new()))
                        .child(policy_card(
                            "Non-closable modal",
                            FocusTrap::new().restore_focus(true).close_on_escape(false),
                        ))
                        .child(policy_card("Disabled scope", FocusTrap::new().disabled())),
                )),
        )
    }
}

fn focus_relative(view: &Entity<FocusTrapDemo>, delta: isize, window: &mut Window, cx: &mut App) {
    let target = view.update(cx, |this, cx| {
        if this.enabled {
            let next = (this.focused_index as isize + delta).rem_euclid(2);
            this.focused_index = next as usize;
        }
        cx.notify();
        this.active_field()
    });
    target.read(cx).focus_handle(cx).focus(window, cx);
}

fn policy_badge(label: &'static str, enabled: bool) -> Tag {
    if enabled {
        Tag::new(label).success().round(true)
    } else {
        Tag::new(label).warning().round(true)
    }
}

fn policy_card(label: &'static str, policy: FocusTrap) -> gpui::AnyElement {
    showcase_card(
        label,
        "Policy data only; no overlay behavior is installed.",
        Space::new()
            .vertical()
            .gap_sm()
            .child(policy_badge("enabled", policy.enabled))
            .child(Text::new(format!(
                "restore_focus: {}",
                policy.restore_focus
            )))
            .child(Text::new(format!(
                "close_on_escape: {}",
                policy.close_on_escape
            ))),
    )
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{KeyUpEvent, Keystroke, TestAppContext, VisualTestContext, px, size};

    struct Surface(Entity<FocusTrapDemo>);

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            liora_components::AppWindowFrame::new("Focus policy", self.0.clone())
        }
    }

    fn press(window: &mut VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        let keystroke =
            window.update(|_, cx| Keystroke::parse_with_os(key, cx.platform_info().os).unwrap());
        window.simulate_event(KeyUpEvent { keystroke });
        window.update(|window, cx| window.draw(cx).clear(cx));
    }

    #[test]
    fn policy_preview_routes_buttons_and_preserves_disabled_selection() {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.update(|cx| render(cx).downcast::<FocusTrapDemo>().unwrap());
        let handle = app.open_window(size(px(1000.0), px(1200.0)), |_, _| Surface(demo.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        let (primary, secondary) = window.update(|window, cx| {
            window.draw(cx).clear(cx);
            let view = demo.read(cx);
            let primary = view.primary_input.read(cx).focus_handle(cx);
            let secondary = view.secondary_input.read(cx).focus_handle(cx);
            window.focus(&primary, cx);
            window.draw(cx).clear(cx);
            (primary, secondary)
        });

        press(&mut window, "tab");
        window.update(|window, _| assert!(secondary.is_focused(window)));
        press(&mut window, "tab");
        press(&mut window, "enter");
        window.simulate_input("secondary");
        window.update(|window, cx| {
            let view = demo.read(cx);
            assert_eq!(
                view.focused_index, 1,
                "Previous must wrap to the second field"
            );
            assert!(secondary.is_focused(window));
            assert_eq!(view.secondary_input.read(cx).value().as_ref(), "secondary");
        });

        press(&mut window, "tab");
        press(&mut window, "tab");
        press(&mut window, "enter");
        window.update(|window, cx| {
            assert_eq!(
                demo.read(cx).focused_index,
                0,
                "Next must wrap to the first field"
            );
            assert!(primary.is_focused(window));
        });

        for _ in 0..4 {
            press(&mut window, "tab");
        }
        press(&mut window, "enter");
        window.update(|window, cx| {
            assert!(!demo.read(cx).enabled);
            assert!(primary.is_focused(window));
        });
        press(&mut window, "tab");
        press(&mut window, "tab");
        press(&mut window, "enter");
        window.simulate_input("primary");
        window.update(|window, cx| {
            let view = demo.read(cx);
            assert_eq!(
                view.focused_index, 0,
                "Disabled policy must preserve selection"
            );
            assert!(primary.is_focused(window));
            assert_eq!(view.primary_input.read(cx).value().as_ref(), "primary");
            assert_eq!(view.secondary_input.read(cx).value().as_ref(), "secondary");
        });
        app.quit();
    }
}
