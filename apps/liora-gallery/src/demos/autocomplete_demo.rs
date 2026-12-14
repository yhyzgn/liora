use gpui::{AnyView, App, Context, Entity, Focusable, Render, Window, prelude::*};
use liora_components::{Autocomplete, AutocompleteItem, Button, Card, Space, Text};
use liora_icons_lucide::IconName;

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| AutocompleteDemo::new(cx)).into()
}

struct AutocompleteDemo {
    basic: Entity<Autocomplete>,
    custom: Entity<Autocomplete>,
    no_suffix: Entity<Autocomplete>,
    disabled: Entity<Autocomplete>,
}

impl AutocompleteDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let suggestions = vec![
            AutocompleteItem::labeled("rust", "Rust"),
            AutocompleteItem::labeled("gpui", "GPUI"),
            AutocompleteItem::labeled("liora", "Liora UI"),
            AutocompleteItem::labeled("element-plus", "Element Plus"),
            AutocompleteItem::labeled("autocomplete", "Autocomplete"),
        ];

        Self {
            basic: cx.new({
                let suggestions = suggestions.clone();
                move |cx| Autocomplete::new(suggestions, cx).placeholder("Search component")
            }),
            custom: cx.new({
                let suggestions = vec![
                    AutocompleteItem::labeled("/dashboard", "Dashboard"),
                    AutocompleteItem::labeled("/settings", "Settings"),
                    AutocompleteItem::labeled("/profile", "Profile"),
                    AutocompleteItem::labeled("/billing", "Billing"),
                ];
                move |cx| {
                    Autocomplete::new(suggestions, cx)
                        .placeholder("Jump to route")
                        .width_lg()
                        .max_suggestions(4)
                        .suffix_icon(IconName::Command)
                        .close_on_click_outside(false)
                        .close_on_escape(false)
                }
            }),
            no_suffix: cx.new({
                let suggestions = suggestions.clone();
                move |cx| {
                    Autocomplete::new(suggestions, cx)
                        .placeholder("No suffix icon")
                        .no_suffix_icon()
                }
            }),
            disabled: cx.new({
                let suggestions = suggestions.clone();
                move |cx| {
                    Autocomplete::new(suggestions, cx)
                        .placeholder("Disabled")
                        .disabled(true)
                }
            }),
        }
    }
}

impl Render for AutocompleteDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Autocomplete 自动补全",
            "输入时展示匹配建议，点击选项回填输入框。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "基础用法",
                    "Try: rust, gpui, liora。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(self.basic.clone())
                        .child(Button::new("Focus autocomplete").on_click(cx.listener(
                            |this, _, window, cx| this.basic.focus_handle(cx).focus(window, cx),
                        )))
                        .child(Text::new("Try: rust, gpui, liora")),
                ))
                .child(section(
                    "自定义建议",
                    "Value and label can be different; this example also disables outside-click and ESC auto-close.",
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(self.custom.clone())
                            .child(Text::new("Value and label can be different, useful for routes or commands.")),
                    )
                    .no_shadow(),
                ))
                .child(section(
                    "无右侧图标",
                    "Suffix icon can be disabled; clear icon still appears only after typing.",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(self.no_suffix.clone())
                        .child(Text::new("Suffix icon can be disabled; clear icon still appears only after typing.")),
                ))
                .child(section("禁用状态", "禁用后不可输入或展开建议。", self.disabled.clone())),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, Focusable};

    #[gpui::test]
    fn autocomplete_gallery_public_focus_types_selects_and_traverses(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Page(Entity<AutocompleteDemo>);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                liora_components::AppWindowFrame::new(
                    "Autocomplete caller",
                    gpui::div()
                        .size_full()
                        .child(self.0.clone())
                        .child(liora_components::PortalLayer),
                )
            }
        }
        cx.update(liora_components::init_liora);
        let demo = cx.new(AutocompleteDemo::new);
        let basic = demo.read_with(cx, |demo, _| demo.basic.clone());
        let custom = demo.read_with(cx, |demo, _| demo.custom.clone());
        let focus = basic.read_with(cx, |control, cx| control.focus_handle(cx));
        let handle = cx.add_window(move |window, cx| {
            window.focus(&focus, cx);
            Page(demo)
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_input("ru");
        window.update(|window, cx| window.draw(cx).clear(cx));
        assert_eq!(basic.read_with(cx, |control, cx| control.value(cx)), "ru");
        for key in ["down", "enter"] {
            window.simulate_keystrokes(key);
            window.update(|window, cx| window.draw(cx).clear(cx));
        }
        assert_eq!(basic.read_with(cx, |control, cx| control.value(cx)), "rust");
        window.simulate_keystrokes("tab");
        window.update(|window, cx| assert!(!basic.read(cx).focus_handle(cx).is_focused(window)));
        window.update(|window, cx| window.draw(cx).clear(cx));
        window.simulate_keystrokes("enter");
        let release = window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
            let keystroke = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            Ok(())
        });
        assert!(release.is_ok(), "{release:?}");
        window.update(|window, cx| assert!(basic.read(cx).focus_handle(cx).is_focused(window)));
        for _ in 0..2 {
            window.update(|window, cx| window.draw(cx).clear(cx));
            window.simulate_keystrokes("tab");
        }
        window.update(|window, cx| assert!(custom.read(cx).focus_handle(cx).is_focused(window)));
        window.simulate_modifiers_change(gpui::Modifiers::shift());
        for _ in 0..2 {
            window.update(|window, cx| window.draw(cx).clear(cx));
            window.simulate_keystrokes("shift-tab");
        }
        window.simulate_modifiers_change(gpui::Modifiers::none());
        window.update(|window, cx| assert!(basic.read(cx).focus_handle(cx).is_focused(window)));
    }
}
