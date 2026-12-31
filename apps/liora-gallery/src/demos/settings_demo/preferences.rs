//! A local preferences editor for the Gallery Settings page.
//! Each workspace keeps its own draft and last saved values until the demo closes.

use gpui::{
    Context, Entity, FocusHandle, Focusable, Render, SharedString, Window, div, prelude::*, px,
};
use liora_components::{Button, Input, Sidebar, Switch};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

pub(super) struct Preferences {
    workspaces: [Workspace; 2],
    active: usize,
}

struct Workspace {
    label: &'static str,
    focus: FocusHandle,
    name: Entity<Input>,
    sync: Entity<Switch>,
    saved_name: SharedString,
    saved_sync: bool,
}

impl Preferences {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        // Bind Enter to its own workspace even if navigation changes during dispatch.
        let defaults = [
            ("个人空间", "我的笔记", true),
            ("团队空间", "设计协作", false),
        ];
        let workspaces = std::array::from_fn(|index| {
            let (label, name, sync) = defaults[index];
            let owner = cx.weak_entity();
            let name_input = cx.new(|cx| {
                Input::new(name, cx)
                    .aria_label("工作区名称")
                    .placeholder("输入工作区名称")
                    .clearable(true)
                    .filter(|value| !value.contains(['\r', '\n']))
                    .on_submit(move |_, _, window, cx| {
                        let _ = owner.update(cx, |this, cx| this.save(index, window, cx));
                    })
            });
            let sync_switch = cx.new(|cx| Switch::new(sync, cx).aria_label("自动同步"));
            // Read the draft only after the child has released its update lease.
            cx.observe(&name_input, |_, _, cx| cx.notify()).detach();
            cx.observe(&sync_switch, |_, _, cx| cx.notify()).detach();
            Workspace {
                label,
                focus: cx.focus_handle().tab_stop(true),
                name: name_input,
                sync: sync_switch,
                saved_name: name.into(),
                saved_sync: sync,
            }
        });
        Self {
            workspaces,
            active: 0,
        }
    }

    fn save(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let workspace = &mut self.workspaces[index];
        let input = workspace.name.read(cx);
        let name = input.value();
        // A candidate belongs to the IME until it commits. Never persist preedit text.
        if input.is_composing() || name.trim().is_empty() {
            window.focus(&workspace.name.focus_handle(cx), cx);
            return;
        }
        workspace.saved_name = if name.trim() == name.as_ref() {
            name
        } else {
            name.trim().to_owned().into()
        };
        workspace.saved_sync = workspace.sync.read(cx).checked();
        workspace.name.update(cx, |input, cx| {
            input.set_value(workspace.saved_name.clone(), cx)
        });
        cx.notify();
    }

    fn select(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.active = index;
        window.focus(&self.workspaces[index].focus, cx);
        cx.notify();
    }

    fn sidebar(&self, cx: &Context<Self>) -> Sidebar {
        let theme = &cx.global::<Config>().theme;
        let rows = self
            .workspaces
            .iter()
            .enumerate()
            .map(|(index, workspace)| self.workspace_row(index, workspace, cx));

        Sidebar::new()
            .id("preferences-sidebar")
            .expanded_width_units(164.0)
            .border(false)
            .background(theme.secondary.bg)
            .rounded_units(theme.radius.lg)
            .content_padding_units(10.0)
            .child(div().flex().flex_col().gap_1().children(rows))
    }

    fn workspace_row(
        &self,
        index: usize,
        workspace: &Workspace,
        cx: &Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let theme = &cx.global::<Config>().theme;
        let selected = self.active == index;
        let color = if selected {
            // The active token keeps text legible over both tinted layers.
            theme.primary.active
        } else {
            theme.neutral.text_1
        };
        let icon = if index == 0 {
            IconName::User
        } else {
            IconName::Users
        };
        // Keep selection distinct from Tab focus and reserve the ring in both states.
        div()
            .id(("preferences-workspace", index))
            .role(gpui::Role::Button)
            .aria_label(workspace.label)
            .track_focus(&workspace.focus)
            .tab_index(0)
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .h(px(38.0))
            .cursor_pointer()
            .rounded(px(theme.radius.md))
            .text_sm()
            .text_color(color)
            .border_2()
            .border_color(gpui::transparent_black())
            .focus_visible(|s| s.border_color(theme.primary.base))
            .when(selected, |row| {
                row.font_weight(gpui::FontWeight::SEMIBOLD)
                    .bg(theme.primary.base.opacity(0.1))
                    .a11y_synthetic_children(|builder| {
                        builder
                            .parent_node()
                            .set_aria_current(gpui::accesskit::AriaCurrent::Page);
                    })
            })
            .when(!selected, |row| row.hover(|s| s.bg(theme.secondary.hover)))
            .child(Icon::new(icon).size(px(16.0)).color(color))
            .child(workspace.label)
            .on_click(cx.listener(move |this, _, window, cx| this.select(index, window, cx)))
            .on_key_down(
                cx.listener(move |this, event: &gpui::KeyDownEvent, window, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "up" => this.select(index.saturating_sub(1), window, cx),
                        "down" => {
                            this.select((index + 1).min(this.workspaces.len() - 1), window, cx)
                        }
                        // GPUI sends one click on key-up.
                        "enter" | "space" => {}
                        _ => return,
                    }
                    cx.stop_propagation();
                }),
            )
    }
}

impl Render for Preferences {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        let workspace = &self.workspaces[self.active];
        let input = workspace.name.read(cx);
        let value = input.value();
        let status = if input.is_composing() {
            "请先确认输入法候选词"
        } else if value.trim().is_empty() {
            "名称不能为空"
        } else if value != workspace.saved_name
            || workspace.sync.read(cx).checked() != workspace.saved_sync
        {
            "有未保存的更改"
        } else {
            "已保存"
        };

        // A single action path serves the button and Return in the name field.
        let editor = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_4()
            .py_2()
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(workspace.label),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child("工作区名称")
                    .child(workspace.name.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div().flex().flex_col().gap_1().child("自动同步").child(
                            div()
                                .text_xs()
                                .text_color(theme.neutral.text_2)
                                .child("在其他设备上同步此工作区的更改"),
                        ),
                    )
                    .child(workspace.sync.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.neutral.text_2)
                            .child(status),
                    )
                    .child(
                        Button::new("保存更改")
                            .id("preferences-save")
                            .primary()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.save(this.active, window, cx)
                            })),
                    ),
            );
        div()
            .flex()
            .w_full()
            .max_w(px(760.0))
            .gap_6()
            .text_sm()
            .text_color(theme.neutral.text_1)
            .child(self.sidebar(cx))
            .child(editor)
    }
}

#[cfg(test)]
mod tests;
