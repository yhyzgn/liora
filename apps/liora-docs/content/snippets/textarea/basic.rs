//! Public focus and read-value feedback, shared by Gallery and Docs.

use gpui::{AppContext, Context, Entity, Focusable, Render, SharedString, Window};
use liora_components::{Button, Space, Text, Textarea};

pub struct TextareaBasicDemo {
    textarea: Entity<Textarea>,
    snapshot: Option<SharedString>,
}

impl TextareaBasicDemo {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            textarea: cx.new(|cx| Textarea::new("Line 1\nLine 2", cx).rows(3)),
            snapshot: None,
        }
    }
}

impl Render for TextareaBasicDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        Space::new()
            .vertical()
            .gap_md()
            .child(
                Space::new()
                    .wrap()
                    .child(Button::new("Focus textarea").on_click(cx.listener(
                        |this, _, window, cx| window.focus(&this.textarea.focus_handle(cx), cx),
                    )))
                    .child(
                        Button::new("Read value").on_click(cx.listener(|this, _, _, cx| {
                            this.snapshot = Some(this.textarea.read(cx).value(cx));
                            cx.notify();
                        })),
                    ),
            )
            .child(self.textarea.clone())
            .child(Text::new("Last read (memory only; no disk write):"))
            .child(Text::new(
                self.snapshot
                    .clone()
                    .unwrap_or_else(|| "No snapshot yet".into()),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{IntoElement, TestAppContext, VisualTestContext};

    struct Surface(Entity<TextareaBasicDemo>);

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            liora_components::AppWindowFrame::new("Textarea public API example", self.0.clone())
        }
    }

    fn press(window: &mut VisualTestContext, key: &str) -> Result<(), Box<dyn std::error::Error>> {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            // GPUI completes frame cleanup inside draw before the next interaction.
            window.draw(cx);
            Ok(())
        })
    }

    #[test]
    fn textarea_public_buttons_preserve_read_snapshot() -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.new(TextareaBasicDemo::new);
        let textarea = demo.read_with(&app, |demo, _| demo.textarea.clone());
        let handle = app.add_window(|_, _| Surface(demo.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus_next(cx);
            window.draw(cx);
        });
        press(&mut window, "enter")?;
        window.update(|window, cx| assert!(textarea.focus_handle(cx).is_focused(window)));
        press(&mut window, "ctrl-a")?;
        window.simulate_input("猫🙂");
        press(&mut window, "enter")?;
        window.simulate_input("e\u{301}");
        press(&mut window, "shift-tab")?;
        press(&mut window, "space")?;
        let snapshot = demo.read_with(&app, |demo, _| demo.snapshot.clone());
        assert_eq!(snapshot.as_deref(), Some("猫🙂\ne\u{301}"));

        press(&mut window, "shift-tab")?;
        press(&mut window, "enter")?;
        window.simulate_input("后");
        window.update(|window, cx| {
            demo.update(cx, |_, cx| cx.notify());
            window.draw(cx);
            assert!(textarea.focus_handle(cx).is_focused(window));
            assert_eq!(textarea.read(cx).value(cx).as_ref(), "猫🙂\ne\u{301}后");
            assert_eq!(demo.read(cx).snapshot.as_deref(), snapshot.as_deref());
        });
        press(&mut window, "shift-tab")?;
        press(&mut window, "enter")?;
        assert_eq!(
            demo.read_with(&app, |demo, _| demo.snapshot.clone())
                .as_deref(),
            Some("猫🙂\ne\u{301}后")
        );
        assert_eq!(snapshot.as_deref(), Some("猫🙂\ne\u{301}"));
        app.quit();
        Ok(())
    }
}
