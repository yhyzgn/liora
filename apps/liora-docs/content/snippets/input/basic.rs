//! Keep the input entities alive across draws.
//! The second field clears itself after a nonempty submission.

use gpui::{AppContext, Context, Entity, Render, Window};
use liora_components::{Input, Space};

struct InputBasicDemo {
    plain: Entity<Input>,
    placeholder: Entity<Input>,
}

impl InputBasicDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            // The limit applies to user edits, not to the initial value or set_value.
            plain: cx.new(|cx| Input::new("", cx).max_length(32)),
            placeholder: cx.new(|cx| {
                Input::new("", cx)
                    .placeholder("Press Enter to clear")
                    .on_submit(|input, value, _, cx| {
                        // Read the retained field and write back without losing keyboard focus.
                        if !value.is_empty() {
                            input.update(cx, |field, cx| field.set_value("", cx));
                        }
                    })
            }),
        }
    }
}

impl Render for InputBasicDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        // Keep Input entities as fields so focus, cursor, and typed value persist.
        Space::new()
            .vertical()
            .gap_md()
            .child(self.plain.clone())
            .child(self.placeholder.clone())
    }
}

fn main() {}
