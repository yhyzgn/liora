//! Stateful grouped actions, matching the Gallery and Docs live demo.

use gpui::{App, AppContext, Context, Entity, IntoElement, Render, Window, prelude::*};
use liora_components::{Button, ButtonGroup, Space, Text};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

struct ButtonGroupDemo {
    last_action: &'static str,
}

fn button_groups(cx: &mut App) -> Entity<ButtonGroupDemo> {
    cx.new(|_| ButtonGroupDemo {
        last_action: "None",
    })
}

impl Render for ButtonGroupDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Space::new()
            .vertical()
            .gap_sm()
            .child(
                ButtonGroup::new()
                    .button(
                        Button::new("Previous")
                            .icon_start(Icon::new(IconName::ArrowLeft))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_action = "Previous";
                                cx.notify();
                            })),
                    )
                    .button(
                        Button::new("Next")
                            .icon_end(Icon::new(IconName::ArrowRight))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_action = "Next";
                                cx.notify();
                            })),
                    ),
            )
            .child(
                ButtonGroup::new()
                    .button(
                        Button::new("Edit")
                            .icon_start(Icon::new(IconName::Pencil))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_action = "Edit";
                                cx.notify();
                            })),
                    )
                    .button(
                        Button::new("Share")
                            .icon_start(Icon::new(IconName::Share2))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_action = "Share";
                                cx.notify();
                            })),
                    )
                    .button(
                        Button::new("Delete")
                            .icon_start(Icon::new(IconName::Trash2))
                            .disabled(true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_action = "Delete";
                                cx.notify();
                            })),
                    ),
            )
            .child(Text::new(format!("Last action: {}", self.last_action)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    struct GroupHost {
        demo: Entity<ButtonGroupDemo>,
    }

    impl Render for GroupHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.demo.clone()
        }
    }

    fn key_event(
        window: &mut gpui::VisualTestContext,
        key: &str,
        down: bool,
    ) -> Result<(), Box<dyn Error>> {
        window.update(|window, cx| -> Result<(), Box<dyn Error>> {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
            let event = if down {
                gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                    keystroke,
                    is_held: false,
                    prefer_character_input: false,
                })
            } else {
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke })
            };
            window.dispatch_event(event, cx);
            // GPUI completes frame cleanup inside draw before the next interaction.
            window.draw(cx);
            Ok(())
        })
    }

    fn press(window: &mut gpui::VisualTestContext, key: &str) -> Result<(), Box<dyn Error>> {
        key_event(window, key, true)?;
        key_event(window, key, false)
    }

    fn button_centers(
        window: &mut gpui::VisualTestContext,
    ) -> Result<Vec<gpui::Point<gpui::Pixels>>, Box<dyn Error>> {
        window.update(|window, cx| {
            window.draw(cx);
            let mut bounds: Vec<_> = window
                .painted_quads()
                .into_iter()
                .filter(|quad| {
                    quad.border_widths.top.0 > 0.0
                        && quad.border_widths.right.0 > 0.0
                        && quad.border_widths.bottom.0 > 0.0
                })
                .map(|quad| quad.bounds)
                .collect();
            bounds.sort_by(|left, right| {
                left.origin
                    .y
                    .0
                    .total_cmp(&right.origin.y.0)
                    .then_with(|| left.origin.x.0.total_cmp(&right.origin.x.0))
            });
            bounds.dedup();
            // Row 1 has two outer-rounded buttons (Previous, Next); row 2 has two
            // outer-rounded ends (Edit, Delete) flanking the square-cornered Share button.
            let [previous, next, edit, delete] = bounds.as_slice() else {
                return Err(format!(
                    "Expected four outer ButtonGroup button borders, found {}: {bounds:?}",
                    bounds.len()
                )
                .into());
            };
            let share = gpui::Bounds::new(
                gpui::point(edit.right(), edit.top()),
                gpui::size(delete.left() - edit.right(), edit.size.height),
            );
            let all = [*previous, *next, *edit, share, *delete];
            let scale = window.scale_factor();
            Ok(all
                .into_iter()
                .map(|bounds| {
                    let center = bounds.center();
                    gpui::point(gpui::px(center.x.0 / scale), gpui::px(center.y.0 / scale))
                })
                .collect())
        })
    }

    fn action(app: &gpui::TestAppContext, demo: &Entity<ButtonGroupDemo>) -> &'static str {
        app.read(|cx| demo.read(cx).last_action)
    }

    #[test]
    fn docs_button_group_dispatches_enabled_actions_and_ignores_disabled_delete()
    -> Result<(), Box<dyn Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let handle = app.add_window(|_, cx| GroupHost {
            demo: button_groups(cx),
        });
        let host = handle.entity(&app)?;
        let demo = app.read(|cx| host.read(cx).demo.clone());
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        let centers = button_centers(&mut window)?;

        window.update(|window, cx| window.focus_next(cx));
        press(&mut window, "enter")?;
        assert_eq!(action(&app, &demo), "Previous");
        press(&mut window, "tab")?;
        press(&mut window, "space")?;
        assert_eq!(action(&app, &demo), "Next");

        for key in ["enter", "space"] {
            key_event(&mut window, key, false)?;
            assert_eq!(action(&app, &demo), "Next");
        }

        for (index, expected) in [(3, "Share"), (4, "Share")] {
            let position = *centers
                .get(index)
                .ok_or("missing ButtonGroup button center")?;
            window.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                        position,
                        button: gpui::MouseButton::Left,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
                window.draw(cx);
            });
            window.update(|window, cx| {
                window.dispatch_event(
                    gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                        position,
                        button: gpui::MouseButton::Left,
                        click_count: 1,
                        ..Default::default()
                    }),
                    cx,
                );
                window.draw(cx);
            });
            assert_eq!(action(&app, &demo), expected);
        }
        app.quit();
        Ok(())
    }
}
