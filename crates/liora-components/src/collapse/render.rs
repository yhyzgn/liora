use super::Collapse;
use crate::{gpui_compat::element_id, motion::pop_in};
use gpui::{ClickEvent, Context, IntoElement, Render, Role, Window, div, prelude::*, px};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

impl Render for Collapse {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        div()
            .flex()
            .flex_col()
            .border_1()
            .border_color(theme.neutral.border)
            .rounded(px(theme.radius.md))
            // Clip item header fills cleanly to the rounded outer container.
            .overflow_hidden()
            .children(self.items.iter().enumerate().map(|(i, item)| {
                let name = item.name.clone();
                let is_active = self.active_names.contains(&name);
                let is_last = i + 1 == self.items.len();
                let header_id = format!("{}-header-{i}", self.id);
                let content_motion_id = format!("{}-content-motion-{i}", self.id);

                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id(element_id(header_id))
                            .role(Role::Button)
                            .aria_label(item.title.clone())
                            .aria_expanded(is_active)
                            .tab_index(0)
                            .cursor_pointer()
                            .px(px(14.0))
                            .py(px(10.0))
                            .border_2()
                            .border_color(theme.primary.base.opacity(0.0))
                            .focus_visible(move |style| style.border_color(theme.primary.base))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .bg(if is_active {
                                theme.neutral.hover
                            } else {
                                theme.neutral.card
                            })
                            .hover(|s| s.bg(theme.neutral.hover))
                            .capture_key_down(|event, window, _| {
                                if event.is_held
                                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                                {
                                    // Held keys must not rearm GPUI's focus-generation click marker
                                    window.prevent_default();
                                }
                            })
                            .on_key_down(|event, window, cx| {
                                let modifiers = event.keystroke.modifiers;
                                if event.keystroke.key == "tab"
                                    && !modifiers.control
                                    && !modifiers.alt
                                    && !modifiers.platform
                                    && !modifiers.function
                                {
                                    if modifiers.shift {
                                        window.focus_prev(cx);
                                    } else {
                                        window.focus_next(cx);
                                    }
                                    cx.stop_propagation();
                                } else if !modifiers.modified()
                                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                                {
                                    cx.stop_propagation();
                                }
                            })
                            .on_click(cx.listener(move |this, event, _, cx| {
                                // Ignore non-left or mismatched mouse button releases so right-clicks
                                // never toggle collapse panels unexpectedly.
                                if let ClickEvent::Mouse(event) = event
                                    && (event.down.button != gpui::MouseButton::Left
                                        || event.up.button != gpui::MouseButton::Left)
                                {
                                    return;
                                }
                                this.toggle(name.clone(), cx);
                                if matches!(event, ClickEvent::Keyboard(_)) {
                                    cx.stop_propagation();
                                }
                            }))
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme.neutral.text_1)
                                    .child(item.title.clone()),
                            )
                            .child(
                                Icon::new(if is_active {
                                    IconName::ChevronDown
                                } else {
                                    IconName::ChevronRight
                                })
                                .size(px(16.0))
                                .color(theme.neutral.icon),
                            ),
                    )
                    .when(!is_last, |s| {
                        s.border_b_1().border_color(theme.neutral.border)
                    })
                    .when(is_active, |s| {
                        s.child(pop_in(
                            element_id(content_motion_id),
                            div()
                                .p_4()
                                .bg(theme.neutral.card)
                                .child((item.content)(window, cx)),
                        ))
                    })
            }))
    }
}
