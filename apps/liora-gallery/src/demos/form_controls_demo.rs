use gpui::{AnyView, App, Context, Entity, IntoElement, Render, Window, prelude::*, rgb};
use liora_components::{
    Checkbox, CheckboxGroup, CheckboxOptionStyle, Input, InputNumber, Radio, RadioGroup,
    RadioOptionStyle, Rate, Select, Slider, Space, Switch, Text, Textarea,
};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

#[path = "../../../liora-docs/content/snippets/textarea/basic.rs"]
mod textarea_basic_example;

fn section(title: &'static str, content: impl IntoElement) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_md()
        .child(Text::new(title).bold())
        .child(content)
}

fn control_row(children: Vec<impl IntoElement>) -> impl IntoElement {
    Space::new().wrap().gap_lg().children(children)
}

fn control_stack(children: Vec<impl IntoElement>) -> impl IntoElement {
    Space::new().vertical().gap_md().children(children)
}

pub fn render_input(cx: &mut App) -> AnyView {
    cx.new(|cx| InputUsage::new(cx)).into()
}

pub struct InputUsage {
    plain: Entity<Input>,
    placeholder: Entity<Input>,
    password: Entity<Input>,
    password_custom: Entity<Input>,
    aligned: Entity<Input>,
    maxlength: Entity<Input>,
    prepend: Entity<Input>,
    append: Entity<Input>,
    composite: Entity<Input>,
    select_prepend: Entity<Input>,
    icon: Entity<Input>,
    clearable: Entity<Input>,
    disabled: Entity<Input>,
}

impl InputUsage {
    fn new(cx: &mut Context<Self>) -> Self {
        let protocol_select = cx.new(|cx| {
            Select::new(vec!["http://", "https://", "ftp://"], Some(1), cx)
                .borderless()
                .radius_right_none()
                .width_xs()
                .text_sm()
                .padding_x_sm()
        });

        Self {
            plain: cx.new(|cx| Input::new("", cx)),
            placeholder: cx.new(|cx| {
                Input::new("", cx)
                    .placeholder("Press Enter to clear")
                    .on_enter(|input, value, _, cx| {
                        // GPUI has returned the field lease, so the handler can read and clear it.
                        if !value.is_empty() && input.read(cx).value().as_ref() == value {
                            input.update(cx, |field, cx| field.set_value("", cx));
                        }
                    })
            }),
            password: cx.new(|cx| Input::new("", cx).password().placeholder("Password")),
            password_custom: cx.new(|cx| Input::new("secret", cx).password().mask_char('*')),
            // Home and End reveal opposite edges without painting over the clear affordance.
            aligned: cx.new(|cx| {
                Input::new(
                    "开头 · A long editable project name with 中文 and emoji 🌙 · 结尾",
                    cx,
                )
                .text_align(gpui::TextAlign::Right)
                .width(gpui::px(240.))
                .clearable(true)
                .placeholder("Right aligned")
            }),
            maxlength: cx.new(|cx| Input::new("", cx).placeholder("Max 5 chars").max_length(5)),
            prepend: cx.new(|cx| Input::new("", cx).prepend_text("http://")),
            append: cx.new(|cx| Input::new("", cx).append_text(".com")),
            composite: cx.new(|cx| {
                Input::new("", cx)
                    .prepend_icon(liora_icons_lucide::IconName::User)
                    .append_text("Admin")
            }),
            select_prepend: cx.new(|cx| {
                let sel = protocol_select.clone();
                Input::new("", cx)
                    .prepend(move |_, _| sel.clone().into_any_element())
                    .placeholder("domain.com")
            }),
            icon: cx.new(|cx| {
                Input::new("", cx)
                    .placeholder("Search")
                    .icon_prefix(liora_icons_lucide::IconName::Search)
                    .clearable(true)
            }),
            clearable: cx.new(|cx| Input::new("Clear me", cx).clearable(true)),
            disabled: cx.new(|cx| Input::new("Disabled", cx).disabled(true)),
        }
    }

    pub fn plain_input(&self) -> Entity<Input> {
        self.plain.clone()
    }
}

impl Render for InputUsage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        control_stack(vec![
            self.plain.clone().into_any_element(),
            self.placeholder.clone().into_any_element(),
            self.password.clone().into_any_element(),
            self.password_custom.clone().into_any_element(),
            self.aligned.clone().into_any_element(),
            self.maxlength.clone().into_any_element(),
            self.prepend.clone().into_any_element(),
            self.append.clone().into_any_element(),
            self.select_prepend.clone().into_any_element(),
            self.composite.clone().into_any_element(),
            self.icon.clone().into_any_element(),
            self.clearable.clone().into_any_element(),
            self.disabled.clone().into_any_element(),
        ])
    }
}

pub fn render_checkbox(cx: &mut App) -> AnyView {
    cx.new(|cx| CheckboxUsage::new(cx)).into()
}

struct CheckboxUsage {
    checked: Entity<Checkbox>,
    unchecked: Entity<Checkbox>,
    labeled: Entity<Checkbox>,
    disabled: Entity<Checkbox>,
    disabled_checked: Entity<Checkbox>,
    group: Entity<CheckboxGroup>,
    buttons_large: Entity<CheckboxGroup>,
    buttons_default: Entity<CheckboxGroup>,
    buttons_small: Entity<CheckboxGroup>,
    buttons_stretch: Entity<CheckboxGroup>,
    styled_cards: Entity<CheckboxGroup>,
    styled_chips: Entity<CheckboxGroup>,
    rich_options: Entity<CheckboxGroup>,
}

impl CheckboxUsage {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            checked: cx.new(|cx| Checkbox::new(true, cx).aria_label("Receive updates")),
            unchecked: cx.new(|cx| Checkbox::new(false, cx).aria_label("Enable reminders")),
            labeled: cx.new(|cx| Checkbox::new(false, cx).label("Label")),
            disabled: cx.new(|cx| {
                Checkbox::new(false, cx)
                    .aria_label("Managed reminders")
                    .disabled(true)
            }),
            disabled_checked: cx.new(|cx| {
                Checkbox::new(true, cx)
                    .aria_label("Managed updates")
                    .disabled(true)
            }),
            group: cx.new(|cx| {
                CheckboxGroup::new(vec!["Option 1", "Option 2", "Option 3"], vec![0, 2], cx)
            }),
            buttons_large: cx.new(|cx| city_checkbox_group(cx).large()),
            buttons_default: cx.new(city_checkbox_group),
            buttons_small: cx.new(|cx| city_checkbox_group(cx).small()),
            buttons_stretch: cx.new(|cx| city_checkbox_group(cx).stretch(true)),
            styled_cards: cx.new(|cx| {
                // Use translucent accent fills and omit hardcoded light card backgrounds
                // so unselected, hovered, and selected states stay legible in dark mode.
                CheckboxGroup::new(vec!["CPU", "Memory", "Network"], vec![0, 2], cx)
                    .horizontal()
                    .option_style(
                        CheckboxOptionStyle::new()
                            .selected_bg(gpui::Hsla::from(rgb(0x3b82f6)).opacity(0.16))
                            .selected_text_color(rgb(0x3b82f6).into())
                            .selected_border_color(rgb(0x3b82f6).into())
                            .hover_bg(gpui::Hsla::from(rgb(0x3b82f6)).opacity(0.08))
                            .radius_units(12.0)
                            .padding_units(14.0, 10.0),
                    )
            }),
            styled_chips: cx.new(|cx| {
                CheckboxGroup::new(vec!["Fast", "Stable", "Secure"], vec![1], cx)
                    .horizontal()
                    .option_style(
                        CheckboxOptionStyle::new()
                            .bg(gpui::transparent_black())
                            .selected_bg(rgb(0x2563eb).into())
                            .selected_text_color(gpui::white())
                            .selected_border_color(rgb(0x2563eb).into())
                            .radius_units(999.0)
                            .padding_units(16.0, 8.0)
                            .show_indicator(false),
                    )
            }),
            rich_options: cx.new(|cx| {
                // Translucent emerald tint preserves theme-adaptive Text foregrounds
                // across light and dark modes on unselected, hover, and selected states.
                CheckboxGroup::new(vec!["Analytics", "Alerts", "Exports"], vec![0, 1], cx)
                    .horizontal()
                    .option_style(
                        CheckboxOptionStyle::new()
                            .selected_bg(gpui::Hsla::from(rgb(0x22c55e)).opacity(0.15))
                            .selected_border_color(rgb(0x22c55e).into())
                            .hover_bg(gpui::Hsla::from(rgb(0x22c55e)).opacity(0.08))
                            .radius_units(14.0)
                            .padding_units(14.0, 12.0)
                            .gap_units(10.0),
                    )
                    .option_renderer(|option| {
                        let description = match option.index {
                            0 => "趋势、漏斗和指标面板",
                            1 => "阈值触发与通知策略",
                            _ => "CSV / JSON 批量导出",
                        };
                        let label = Space::new()
                            .gap_sm()
                            .align_center()
                            .child(Text::new(option.label.clone()).nowrap())
                            .when(option.selected, |s| {
                                s.child(Icon::new(IconName::BadgeCheck).size_xs())
                            });

                        Space::new()
                            .vertical()
                            .gap_xs()
                            .child(label)
                            .child(Text::new(description).xs().nowrap())
                            .into_any_element()
                    })
            }),
        }
    }
}

impl Render for CheckboxUsage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Space::new()
            .vertical()
            .gap_xl()
            .child(section(
                "Basic",
                control_row(vec![
                    self.checked.clone().into_any_element(),
                    self.unchecked.clone().into_any_element(),
                    self.labeled.clone().into_any_element(),
                    self.disabled.clone().into_any_element(),
                    self.disabled_checked.clone().into_any_element(),
                ]),
            ))
            .child(section(
                "Group",
                control_stack(vec![
                    self.group.clone().into_any_element(),
                    self.buttons_large.clone().into_any_element(),
                    self.buttons_default.clone().into_any_element(),
                    self.buttons_small.clone().into_any_element(),
                    self.buttons_stretch.clone().into_any_element(),
                ]),
            ))
            .child(section(
                "Custom option style / layout",
                control_stack(vec![
                    self.styled_cards.clone().into_any_element(),
                    self.styled_chips.clone().into_any_element(),
                    self.rich_options.clone().into_any_element(),
                ]),
            ))
    }
}

pub fn render_radio(cx: &mut App) -> AnyView {
    cx.new(|cx| RadioUsage::new(cx)).into()
}

struct RadioUsage {
    checked: Entity<Radio>,
    unchecked: Entity<Radio>,
    labeled: Entity<Radio>,
    disabled: Entity<Radio>,
    disabled_checked: Entity<Radio>,
    group: Entity<RadioGroup>,
    buttons_large: Entity<RadioGroup>,
    buttons_default: Entity<RadioGroup>,
    buttons_small: Entity<RadioGroup>,
    buttons_stretch: Entity<RadioGroup>,
    group_disabled: Entity<RadioGroup>,
    styled_cards: Entity<RadioGroup>,
    styled_chips: Entity<RadioGroup>,
    rich_options: Entity<RadioGroup>,
}

impl RadioUsage {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            checked: cx.new(|cx| Radio::new(true, cx)),
            unchecked: cx.new(|cx| Radio::new(false, cx)),
            labeled: cx.new(|cx| Radio::new(false, cx).label("Label")),
            disabled: cx.new(|cx| Radio::new(false, cx).disabled(true)),
            disabled_checked: cx.new(|cx| Radio::new(true, cx).disabled(true)),
            group: cx.new(|cx| RadioGroup::new(vec!["Option A", "Option B", "Option C"], 1, cx)),
            buttons_large: cx.new(|cx| city_radio_group(cx).large()),
            buttons_default: cx.new(city_radio_group),
            buttons_small: cx.new(|cx| city_radio_group(cx).small()),
            buttons_stretch: cx.new(|cx| city_radio_group(cx).stretch(true)),
            group_disabled: cx
                .new(|cx| RadioGroup::new(vec!["Disabled A", "Disabled B"], 0, cx).disabled(true)),
            styled_cards: cx.new(|cx| {
                // Translucent cyan accents adapt cleanly to both light and dark cards
                // without washing out theme foreground text on hover or selection.
                RadioGroup::new(vec!["Daily", "Weekly", "Monthly"], 1, cx)
                    .horizontal()
                    .option_style(
                        RadioOptionStyle::new()
                            .selected_bg(gpui::Hsla::from(rgb(0x06b6d4)).opacity(0.16))
                            .selected_text_color(rgb(0x06b6d4).into())
                            .selected_border_color(rgb(0x06b6d4).into())
                            .hover_bg(gpui::Hsla::from(rgb(0x06b6d4)).opacity(0.08))
                            .radius_units(12.0)
                            .padding_units(14.0, 10.0),
                    )
            }),
            styled_chips: cx.new(|cx| {
                RadioGroup::new(vec!["Low", "Medium", "High"], 2, cx)
                    .horizontal()
                    .option_style(
                        RadioOptionStyle::new()
                            .bg(gpui::transparent_black())
                            .selected_bg(rgb(0x7c3aed).into())
                            .selected_text_color(gpui::white())
                            .selected_border_color(rgb(0x7c3aed).into())
                            .radius_units(999.0)
                            .padding_units(16.0, 8.0)
                            .show_indicator(false),
                    )
            }),
            rich_options: cx.new(|cx| {
                // Translucent amber tint keeps rich Text and Icon children legible in
                // both light and dark themes across unselected, hover, and selected states.
                RadioGroup::new(vec!["Starter", "Team", "Enterprise"], 1, cx)
                    .horizontal()
                    .option_style(
                        RadioOptionStyle::new()
                            .selected_bg(gpui::Hsla::from(rgb(0xf59e0b)).opacity(0.15))
                            .selected_border_color(rgb(0xf59e0b).into())
                            .hover_bg(gpui::Hsla::from(rgb(0xf59e0b)).opacity(0.08))
                            .radius_units(14.0)
                            .padding_units(14.0, 12.0)
                            .gap_units(10.0),
                    )
                    .option_renderer(|option| {
                        let (icon, description) = match option.index {
                            0 => (IconName::Rocket, "个人试用与轻量项目"),
                            1 => (IconName::Users, "团队协作与权限控制"),
                            _ => (IconName::Building2, "审计、SLA 和专属支持"),
                        };
                        let label = Space::new()
                            .gap_sm()
                            .align_center()
                            .child(Text::new(option.label.clone()).nowrap())
                            .when(option.selected, |s| {
                                s.child(Icon::new(IconName::CircleCheck).size_xs())
                            });

                        Space::new()
                            .gap_sm()
                            .align_start()
                            .child(Icon::new(icon).size_md())
                            .child(
                                Space::new()
                                    .vertical()
                                    .gap_xs()
                                    .child(label)
                                    .child(Text::new(description).xs().nowrap()),
                            )
                            .into_any_element()
                    })
            }),
        }
    }
}

impl Render for RadioUsage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Space::new()
            .vertical()
            .gap_xl()
            .child(section(
                "Basic",
                control_row(vec![
                    self.checked.clone().into_any_element(),
                    self.unchecked.clone().into_any_element(),
                    self.labeled.clone().into_any_element(),
                    self.disabled.clone().into_any_element(),
                    self.disabled_checked.clone().into_any_element(),
                ]),
            ))
            .child(section(
                "Group",
                control_stack(vec![
                    self.group.clone().into_any_element(),
                    self.buttons_large.clone().into_any_element(),
                    self.buttons_default.clone().into_any_element(),
                    self.buttons_small.clone().into_any_element(),
                    self.buttons_stretch.clone().into_any_element(),
                    self.group_disabled.clone().into_any_element(),
                ]),
            ))
            .child(section(
                "Custom option style / layout",
                control_stack(vec![
                    self.styled_cards.clone().into_any_element(),
                    self.styled_chips.clone().into_any_element(),
                    self.rich_options.clone().into_any_element(),
                ]),
            ))
    }
}

pub fn render_switch(cx: &mut App) -> AnyView {
    cx.new(|cx| SwitchUsage {
        on: cx.new(|cx| Switch::new(true, cx).aria_label("Notifications")),
        off: cx.new(|cx| Switch::new(false, cx).aria_label("Auto sync")),
        disabled: cx.new(|cx| {
            Switch::new(false, cx)
                .aria_label("Managed auto sync")
                .disabled(true)
        }),
        disabled_on: cx.new(|cx| {
            Switch::new(true, cx)
                .aria_label("Managed notifications")
                .disabled(true)
        }),
    })
    .into()
}

struct SwitchUsage {
    on: Entity<Switch>,
    off: Entity<Switch>,
    disabled: Entity<Switch>,
    disabled_on: Entity<Switch>,
}

impl Render for SwitchUsage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        control_row(vec![
            self.on.clone().into_any_element(),
            self.off.clone().into_any_element(),
            self.disabled.clone().into_any_element(),
            self.disabled_on.clone().into_any_element(),
        ])
    }
}

pub fn render_input_number(cx: &mut App) -> AnyView {
    cx.new(|cx| InputNumberUsage {
        basic: cx.new(|cx| InputNumber::new(10.0, cx).min(0.0).max(10.0)),
        vertical: cx.new(|cx| {
            InputNumber::new(5.0, cx)
                .min(0.0)
                .max(10.0)
                .controls_position(liora_components::InputNumberControlsPosition::Right)
        }),
        precision: cx.new(|cx| InputNumber::new(1.23, cx).precision(2).step(0.01)),
    })
    .into()
}

struct InputNumberUsage {
    basic: Entity<InputNumber>,
    vertical: Entity<InputNumber>,
    precision: Entity<InputNumber>,
}

impl Render for InputNumberUsage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        control_stack(vec![
            // Exercise native stepping and cancellation in both button layouts.
            Text::new("Tab to a field and use ↑ or ↓ to step. Drag off a button before releasing to cancel.")
                .into_any_element(),
            self.basic.clone().into_any_element(),
            self.vertical.clone().into_any_element(),
            self.precision.clone().into_any_element(),
        ])
    }
}

pub fn render_textarea(cx: &mut App) -> AnyView {
    cx.new(|cx| TextareaUsage {
        basic: cx
            .new(textarea_basic_example::TextareaBasicDemo::new)
            .into(),
        limit: cx.new(|cx| Textarea::new("Limited content", cx).max_length(50).rows(2)),
    })
    .into()
}

struct TextareaUsage {
    basic: AnyView,
    limit: Entity<Textarea>,
}

impl Render for TextareaUsage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        control_stack(vec![
            self.basic.clone().into_any_element(),
            self.limit.clone().into_any_element(),
        ])
    }
}

pub fn render_slider(cx: &mut App) -> AnyView {
    cx.new(|cx| SliderUsage {
        basic: {
            // The host reads the committed child value on the next draw without retaining itself.
            let host = cx.weak_entity();
            cx.new(|cx| {
                Slider::new(50.0, cx)
                    .aria_label("Basic slider")
                    .on_change(move |_, _, cx| {
                        let _ = host.update(cx, |_, cx| cx.notify());
                    })
            })
        },
        step: cx.new(|cx| {
            Slider::new(20.0, cx)
                .step(10.0)
                .aria_label("Stepped slider")
        }),
        disabled: cx.new(|cx| {
            Slider::new(50.0, cx)
                .disabled(true)
                .aria_label("Disabled slider")
        }),
    })
    .into()
}

struct SliderUsage {
    basic: Entity<Slider>,
    step: Entity<Slider>,
    disabled: Entity<Slider>,
}

impl Render for SliderUsage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        control_stack(vec![
            Text::new("Keyboard: Tab to a slider, use arrows to change by one step, Home/End to reach either endpoint")
                .into_any_element(),
            self.basic.clone().into_any_element(),
            Text::new(format!("Value: {}", self.basic.read(cx).value())).into_any_element(),
            self.step.clone().into_any_element(),
            self.disabled.clone().into_any_element(),
        ])
    }
}

pub fn render_rate(cx: &mut App) -> AnyView {
    cx.new(|cx| RateUsage {
        basic: {
            // Notify the host only on commit, keeping hover previews out of its saved label.
            let host = cx.weak_entity();
            cx.new(|cx| {
                Rate::new(3.0, cx).on_change(move |_, _, cx| {
                    let _ = host.update(cx, |_, cx| cx.notify());
                })
            })
        },
        custom: cx.new(|cx| Rate::new(4.0, cx).max(10)),
    })
    .into()
}

struct RateUsage {
    basic: Entity<Rate>,
    custom: Entity<Rate>,
}

impl Render for RateUsage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        control_stack(vec![
            Text::new("Preview with arrows or Home/End. Enter or Space commits, Esc cancels.")
                .into_any_element(),
            self.basic.clone().into_any_element(),
            Text::new(format!("Saved rating: {} / 5", self.basic.read(cx).value()))
                .into_any_element(),
            self.custom.clone().into_any_element(),
        ])
    }
}

pub fn render_select(cx: &mut App) -> AnyView {
    cx.new(|cx| SelectUsage {
        basic: cx.new(|cx| {
            Select::new(
                vec!["Apple", "Banana", "Orange", "Grape", "Watermelon"],
                Some(1),
                cx,
            )
        }),
    })
    .into()
}

struct SelectUsage {
    basic: Entity<Select>,
}

impl Render for SelectUsage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.basic.clone()
    }
}

fn city_radio_group(cx: &mut Context<RadioGroup>) -> RadioGroup {
    RadioGroup::new(
        vec!["New York", "Washington", "Los Angeles", "Chicago"],
        1,
        cx,
    )
    .button()
}

fn city_checkbox_group(cx: &mut Context<CheckboxGroup>) -> CheckboxGroup {
    CheckboxGroup::new(
        vec!["New York", "Washington", "Los Angeles", "Chicago"],
        vec![1],
        cx,
    )
    .button()
}

#[cfg(test)]
mod radio_keyboard_tests {
    use super::*;

    #[test]
    fn city_radio_factory_arrows_change_selection_once() {
        use gpui::Focusable;
        use std::{cell::RefCell, rc::Rc};
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| {
            city_radio_group(cx).on_change(move |index, _, _| observed.borrow_mut().push(index))
        });
        let group = handle.root(&mut app).unwrap();
        let focus = group.read_with(&app, |group, cx| group.focus_handle(cx));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&focus, cx);
            window.draw(cx);
        });
        for key in ["right", "left", "up", "up"] {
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
        assert_eq!(*changes.borrow(), [2, 1, 0]);
        app.quit();
    }
}

#[cfg(test)]
mod checkbox_keyboard_tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    fn press(window: &mut gpui::VisualTestContext, key: &str) {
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
    fn city_checkbox_group_factory_keyboard_changes_selection_once() {
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let handle = app.add_window(move |_, cx| {
            city_checkbox_group(cx)
                .on_change(move |selected, _, _| observed.borrow_mut().push(selected))
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        press(&mut window, "space");
        assert_eq!(*changes.borrow(), [vec![0, 1]]);
        press(&mut window, "enter");
        assert_eq!(*changes.borrow(), [vec![0, 1], vec![1]]);
        app.quit();
    }
}
