//! Basic Autocomplete.

use gpui::{AppContext, Context, Focusable, Render, Window};
use liora_components::{Autocomplete, AutocompleteItem, Button, Space};

struct AutocompleteBasicDemo {
    input: gpui::Entity<Autocomplete>,
}

impl AutocompleteBasicDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let suggestions = vec![
            AutocompleteItem::labeled("rust", "Rust"),
            AutocompleteItem::labeled("gpui", "GPUI"),
            AutocompleteItem::labeled("liora", "Liora UI"),
        ];

        Self {
            input: cx.new(|cx| Autocomplete::new(suggestions, cx).placeholder("Search component")),
        }
    }
}

impl Render for AutocompleteBasicDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        Space::new()
            .vertical()
            .gap_md()
            .child(self.input.clone())
            .child(Button::new("Focus autocomplete").on_click(
                cx.listener(|this, _, window, cx| this.input.focus_handle(cx).focus(window, cx)),
            ))
    }
}

fn main() {}
