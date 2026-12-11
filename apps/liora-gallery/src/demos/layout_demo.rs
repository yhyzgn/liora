use gpui::{App, Context, Entity, IntoElement, Render, Role, Subscription, Window, prelude::*};
use liora_components::{Accessible, Button, Col, Divider, Flex, Input, Row, Space, Text};
use liora_core::Config;

use liora_components::layout_helpers::{page, section};

pub fn render(cx: &mut App) -> Entity<LayoutDemo> {
    cx.new(|cx| LayoutDemo {
        accessible: render_accessible(cx),
    })
}

pub struct LayoutDemo {
    accessible: Entity<AccessibleDemo>,
}
impl Render for LayoutDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        page(
            "Layout 布局",
            "分割线、间距和栅格布局。",
            Space::new()
                .vertical()
                .gap_xl()
                .child(section(
                    "Divider 分割线",
                    "基础分割线、带文字分割线和垂直分割线。",
                    Space::new()
                        .vertical()
                        .gap_sm()
                        .child(Text::new("Horizontal (default)"))
                        .child(Divider::new())
                        .child(Text::new("With label"))
                        .child(Divider::new().label("Center Text"))
                        .child(Text::new("Vertical parent 60 px"))
                        .child(
                            Flex::new()
                                .row()
                                .height_units(60.0)
                                .border()
                                .border_color(gpui::rgb(0x64748b).into())
                                .gap_lg()
                                .align_center()
                                .child(Text::new("Left 60"))
                                .child(Divider::new().vertical())
                                .child(Text::new("Right 60")),
                        )
                        .child(Text::new("Vertical parent 40 px (label ignored)"))
                        .child(
                            Flex::new()
                                .row()
                                .height_units(40.0)
                                .border()
                                .border_color(gpui::rgb(0x64748b).into())
                                .gap_lg()
                                .align_center()
                                .child(Text::new("Left 40"))
                                .child(Divider::new().vertical().label("Ignored vertical label"))
                                .child(Text::new("Right 40")),
                        ),
                ))
                .child(section(
                    "Space 间距",
                    "横向和纵向间距组合。",
                    Space::new()
                        .vertical()
                        .gap_sm()
                        .child(Text::new("Horizontal gap (default 8px):"))
                        .child(
                            Space::new()
                                .child(Button::new("Button 1"))
                                .child(Button::new("Button 2"))
                                .child(Button::new("Button 3")),
                        )
                        .child(Text::new("Vertical gap:"))
                        .child(
                            Space::new()
                                .vertical()
                                .gap_xl()
                                .child(Button::new("Vertical 1").primary())
                                .child(Button::new("Vertical 2").primary()),
                        ),
                ))
                .child(section(
                    "Grid 栅格 (24格)",
                    "使用 Row 和 Col 组合不同 span。",
                    Space::new()
                        .vertical()
                        .gap_sm()
                        .child(Row::new().column(Col::new(24).child(grid_box(
                            theme,
                            "span 24",
                            gpui::blue(),
                        ))))
                        .child(
                            Row::new()
                                .column(Col::new(12).child(grid_box(theme, "span 12", gpui::red())))
                                .column(Col::new(12).child(grid_box(
                                    theme,
                                    "span 12",
                                    gpui::green(),
                                ))),
                        )
                        .child(
                            Row::new()
                                .column(Col::new(8).child(grid_box(theme, "span 8", gpui::blue())))
                                .column(Col::new(8).child(grid_box(theme, "span 8", gpui::red())))
                                .column(Col::new(8).child(grid_box(
                                    theme,
                                    "span 8",
                                    gpui::green(),
                                ))),
                        )
                        .child(
                            Row::new()
                                .column(Col::new(6).child(grid_box(theme, "span 6", gpui::blue())))
                                .column(Col::new(6).child(grid_box(theme, "span 6", gpui::red())))
                                .column(Col::new(6).child(grid_box(theme, "span 6", gpui::green())))
                                .column(Col::new(6).child(grid_box(theme, "span 6", gpui::blue()))),
                        ),
                ))
                .child(section(
                    "Accessible metadata",
                    "Metadata wrapper around a retained native Input.",
                    self.accessible.clone(),
                )),
        )
    }
}

fn grid_box(theme: &liora_theme::Theme, text: &str, color: gpui::Hsla) -> impl IntoElement {
    Flex::new()
        .row()
        .bg(color.opacity(0.5))
        .height_units(36.0)
        .rounded_units(4.0)
        .center()
        .text_color(theme.neutral.text_1)
        .text_xs()
        .child(text.to_string())
}

pub fn render_accessible(cx: &mut App) -> Entity<AccessibleDemo> {
    cx.new(AccessibleDemo::new)
}

pub struct AccessibleDemo {
    input: Entity<Input>,
    _subscription: Subscription,
}

impl AccessibleDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| Input::new("", cx).placeholder("Type a project name"));
        let subscription = cx.observe(&input, |_, _, cx| cx.notify());
        Self {
            input,
            _subscription: subscription,
        }
    }
}

impl Render for AccessibleDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Space::new()
            .vertical()
            .gap_sm()
            .child(Text::new("Project name"))
            .child(
                Accessible::new("layout.project-name", self.input.clone())
                    .role(Role::Group)
                    .label("Project name")
                    .description(
                        "Enter the project name; the native input retains keyboard editing.",
                    ),
            )
            .child(Text::new(format!(
                "Project value: {}",
                self.input.read(cx).value()
            )))
    }
}
