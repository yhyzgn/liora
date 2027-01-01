use gpui::{
    AnimationExt, AnyElement, AnyView, App, Context, Render, Window, div, prelude::*, px, rgb,
};
use liora_components::layout_helpers::{page, section, showcase_card, showcase_grid};
use liora_components::{Button, Label, MotionSpring, Space, Spinner, Text};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

pub fn render(cx: &mut App) -> AnyView {
    let spring = render_spring(cx);
    cx.new(|_| SpinnerDemo { spring }).into()
}

struct SpinnerDemo {
    spring: AnyView,
}

impl Render for SpinnerDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "Spinner 旋转加载",
            "独立的细粒度加载图标，适合按钮、状态栏、工具栏、列表行和卡片局部刷新。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "Size comparison",
                    // Compare a scene-animated SVG with the same asset at rest.
                    "滚出后再回到这里，左侧图标会同步旋转。减少动态效果时可与右侧静态图标比较。",
                    spinner_size_comparison(),
                ))
                .child(section(
                    "Spinner showcase",
                    "每个 Spinner 都放在同一规格的状态卡片里展示尺寸、语义色和组合关系。",
                    showcase_grid(vec![
                        spinner_card(
                            "Small / inline",
                            "按钮、菜单项、状态栏短文本。",
                            Spinner::new().small(),
                        ),
                        spinner_card("Default / row", "列表行、工具栏后台任务。", Spinner::new()),
                        spinner_card(
                            "Large / panel",
                            "卡片局部刷新或较强状态提示。",
                            Spinner::new().large(),
                        ),
                        spinner_card(
                            "Custom icon",
                            "RefreshCw 保持同一 spin motion。",
                            Spinner::new().icon(IconName::RefreshCw).size(px(22.0)),
                        ),
                        spinner_card(
                            "Syncing",
                            "同步远端配置中。",
                            Spinner::new().large().color(rgb(0x2563eb).into()),
                        ),
                        spinner_card(
                            "Verifying",
                            "等待校验服务返回。",
                            Spinner::new().large().color(rgb(0x16a34a).into()),
                        ),
                        spinner_card(
                            "Retrying",
                            "网络不稳定，正在重试。",
                            Spinner::new().large().color(rgb(0xf59e0b).into()),
                        ),
                        spinner_card(
                            "Recovering",
                            "错误恢复任务仍在运行。",
                            Spinner::new().large().color(rgb(0xdc2626).into()),
                        ),
                    ]),
                ))
                .child(section(
                    "Native spring motion",
                    "快速重复点击可以重定向动画；同一 element ID 保留位置与速度，不重启动画。",
                    self.spring.clone(),
                ))
                .child(section(
                    "组合场景",
                    "Spinner 是独立控件，不需要 Loading 遮罩；可以嵌入任何 Liora 组合。",
                    showcase_grid(vec![
                        showcase_card(
                            "Buttons",
                            "把 Spinner 放入按钮 icon slot。",
                            Space::new()
                                .wrap()
                                .gap_md()
                                .child(
                                    Button::new("Syncing")
                                        .primary()
                                        .icon_start(Spinner::new().small().into_any_element()),
                                )
                                .child(
                                    Button::new("Exporting")
                                        .icon_start(Spinner::new().small().into_any_element()),
                                ),
                        )
                        .into_any_element(),
                        showcase_card(
                            "Inline status",
                            "与 Label/Text 组成局部任务状态。",
                            Space::new()
                                .vertical()
                                .gap_sm()
                                .child(
                                    Label::new("Fetching metrics")
                                        .custom_icon(Spinner::new().small()),
                                )
                                .child(Text::new("12 jobs queued").xs()),
                        )
                        .into_any_element(),
                        spinner_card(
                            "Background export",
                            "Exporting reports.zip · 42%",
                            Spinner::new().icon(IconName::LoaderCircle).large(),
                        ),
                    ]),
                )),
        )
    }
}

pub fn render_spring(cx: &mut App) -> AnyView {
    cx.new(|_| SpringDemo {
        expanded: false,
        mounted: true,
    })
    .into()
}

struct SpringDemo {
    expanded: bool,
    mounted: bool,
}

impl Render for SpringDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = px(if self.expanded { 48.0 } else { 8.0 });
        Space::new()
            .vertical()
            .gap_md()
            .child(
                Space::new()
                    .gap_md()
                    .wrap()
                    .child(Button::new("Toggle spring target").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.expanded = !this.expanded;
                            cx.notify();
                        },
                    )))
                    .child(
                        Button::new(if self.mounted {
                            "Remove spring"
                        } else {
                            "Restore spring"
                        })
                        .id("spinner-demo-spring-mount")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mounted = !this.mounted;
                            cx.notify();
                        })),
                    ),
            )
            .child(Text::new(format!(
                "Spring target: {} | Spring mounted: {}",
                if self.expanded { "48 px" } else { "8 px" },
                self.mounted,
            )))
            .when(self.mounted, |column| {
                column.child(
                    Space::new()
                        .align_center()
                        .child(Text::new("Origin"))
                        .child(Text::new("Interruptible native spring"))
                        .with_spring(
                            "spinner-demo-spring-gap",
                            MotionSpring::Snappy.animation_to(gap),
                            |row, gap| row.gap(gap),
                        ),
                )
            })
    }
}

fn spinner_size_comparison() -> impl IntoElement {
    let icon = IconName::RefreshCw;
    // Match the icon and color so reduced motion isolates the paint size.
    let color = rgb(0x2563eb).into();
    div()
        .flex()
        .gap_4()
        .children([14.0, 24.0, 32.0].map(|size| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(Text::new(format!("{size} px")).xs())
                .child(Spinner::new().icon(icon).size(px(size)).color(color))
                .child(Icon::new(icon).size(px(size)).color(color))
        }))
}

fn spinner_card(title: &'static str, detail: &'static str, spinner: Spinner) -> AnyElement {
    showcase_card(
        title,
        detail,
        Space::new()
            .gap_md()
            .align_center()
            .child(spinner)
            .child(Text::new(detail).xs().wrap()),
    )
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext};

    fn press(window: &mut VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
        });
    }

    #[test]
    fn spring_controls_retarget_and_remount_without_losing_target() {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        app.update(|cx| cx.set_reduce_motion(true));
        let handle = app.add_window(|_, _| SpringDemo {
            expanded: false,
            mounted: true,
        });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        press(&mut window, "space");
        app.read(|cx| assert!(handle.read(cx).unwrap().expanded));

        window.update(|window, cx| window.focus_next(cx));
        press(&mut window, "enter");
        app.read(|cx| {
            let demo = handle.read(cx).unwrap();
            assert!(!demo.mounted);
            assert!(demo.expanded, "removing the row must preserve its target");
        });
        press(&mut window, "space");
        app.read(|cx| {
            let demo = handle.read(cx).unwrap();
            assert!(
                demo.mounted,
                "the relabeled mount button must remain usable"
            );
            assert!(demo.expanded, "restoring the row must preserve its target");
        });

        window.update(|window, cx| window.focus_prev(cx));
        press(&mut window, "enter");
        app.read(|cx| {
            let demo = handle.read(cx).unwrap();
            assert!(!demo.expanded);
            assert!(demo.mounted);
        });
        app.quit();
    }
}
