use gpui::{App, AppContext, Context, Entity, IntoElement, Render, SharedString, Window};
use liora_components::{HotkeyBinding, HotkeyInput, Space, Text, Title};

pub fn render(cx: &mut App) -> Entity<HotkeyInputDemo> {
    cx.new(HotkeyInputDemo::new)
}

pub struct HotkeyInputDemo {
    quick_open: Entity<HotkeyInput>,
    toggle_monitor: Entity<HotkeyInput>,
    disabled: Entity<HotkeyInput>,
    status: SharedString,
}

impl HotkeyInputDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let demo = cx.weak_entity();
        let quick_open = cx.new(|cx| {
            HotkeyInput::new(cx)
                .id("gallery-hotkey-quick-open")
                .value(HotkeyBinding::new("k").control().shift())
                .on_change(move |binding, _window, cx| {
                    let label = binding
                        .map(HotkeyBinding::display_string)
                        .unwrap_or_else(|| "已清除".into());
                    if let Some(demo) = demo.upgrade() {
                        demo.update(cx, |this, cx| {
                            this.status = format!("全局唤起快捷键已更新为：{label}").into();
                            cx.notify();
                        });
                    }
                })
        });

        let toggle_monitor = cx.new(|cx| {
            HotkeyInput::new(cx)
                .id("gallery-hotkey-monitor")
                .placeholder("点击后按下组合键（例如 Alt+M）")
        });

        let disabled = cx.new(|cx| {
            HotkeyInput::new(cx)
                .id("gallery-hotkey-disabled")
                .value(HotkeyBinding::new("q").control())
                .disabled(true)
        });

        Self {
            quick_open,
            toggle_monitor,
            disabled,
            status: "点击输入框进入录制态，按下组合键完成绑定，Esc 取消，Backspace 清除。".into(),
        }
    }
}

impl Render for HotkeyInputDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Space::new()
            .vertical()
            .gap_lg()
            .child(Title::new("HotkeyInput 快捷键录制器").h3())
            .child(Text::new(self.status.clone()).sm())
            .child(
                Space::new()
                    .vertical()
                    .gap_md()
                    .child(
                        Space::new()
                            .gap_md()
                            .align_center()
                            .child(Text::new("全局唤起").sm())
                            .child(self.quick_open.clone()),
                    )
                    .child(
                        Space::new()
                            .gap_md()
                            .align_center()
                            .child(Text::new("切换监控浮窗").sm())
                            .child(self.toggle_monitor.clone()),
                    )
                    .child(
                        Space::new()
                            .gap_md()
                            .align_center()
                            .child(Text::new("禁用态").sm())
                            .child(self.disabled.clone()),
                    ),
            )
    }
}
