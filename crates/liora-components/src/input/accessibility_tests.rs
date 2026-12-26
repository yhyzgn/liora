use super::Input;
use gpui::{
    AppContext, Context, Entity, Focusable, IntoElement, ParentElement, Render, TestAppContext,
    VisualTestContext, Window,
    accesskit::{Node, NodeId, TextPosition, TextSelection},
};

fn selection(input: &Input) -> TextSelection {
    let runs = input.accessible_text_runs();
    Input::accessible_text_selection(&runs, input.directed_selection(), |index| {
        NodeId(100 + index as u64)
    })
}

fn position(run: u64, character_index: usize) -> TextPosition {
    TextPosition {
        node: NodeId(100 + run),
        character_index,
    }
}

struct Surface(Entity<Input>);

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        crate::AppWindowFrame::new("Input selection", gpui::div().child(self.0.clone()))
    }
}

#[test]
fn dispatched_unicode_crlf_caret_and_bidirectional_selection_keep_exact_metadata_and_edits() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let input = app.new(|cx| Input::new("猫😀\r\nA\n", cx).min_rows(3));
    let handle = app.add_window(|_, _| Surface(input.clone()));
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| {
        input.update(cx, |input, cx| input.set_selection(0..0, cx));
        window.focus(&input.focus_handle(cx), cx);
        window.draw(cx).clear(cx);
    });
    for expected in [
        position(0, 0),
        position(0, 1),
        position(0, 2),
        position(0, 3), // The legitimate public caret between CR and LF.
        position(1, 0),
        position(1, 1),
        position(2, 0),
    ] {
        window.update(|_, cx| {
            assert_eq!(
                selection(input.read(cx)),
                TextSelection {
                    anchor: expected,
                    focus: expected
                }
            );
            assert_eq!(input.read(cx).value().as_ref(), "猫😀\r\nA\n");
        });
        window.simulate_keystrokes("right");
    }
    window.simulate_keystrokes("left left shift-left shift-left shift-left");
    window.update(|_, cx| {
        assert_eq!(
            selection(input.read(cx)),
            TextSelection {
                anchor: position(1, 0),
                focus: position(0, 1)
            }
        );
    });
    window.simulate_input("X");
    window.update(|_, cx| assert_eq!(input.read(cx).value().as_ref(), "猫XA\n"));

    window.update(|_, cx| {
        input.update(cx, |input, cx| {
            input.set_value("猫😀\r\nA\n", cx);
            input.set_selection(3..3, cx);
        });
    });
    window.simulate_keystrokes("shift-right shift-right shift-right");
    window.update(|_, cx| {
        assert_eq!(
            selection(input.read(cx)),
            TextSelection {
                anchor: position(0, 1),
                focus: position(1, 0)
            }
        );
    });
    window.simulate_input("Y");
    window.update(|_, cx| assert_eq!(input.read(cx).value().as_ref(), "猫YA\n"));
    app.quit();
}

#[test]
fn selection_metadata_preserves_empty_combining_and_chunk_boundary_positions() {
    let mut app = TestAppContext::single();
    let input = app.new(|cx| Input::new("", cx));
    input.update(&mut app, |input, cx| {
        assert_eq!(
            selection(input),
            TextSelection {
                anchor: position(0, 0),
                focus: position(0, 0)
            }
        );
        input.set_value("e\u{301}😀", cx);
        input.set_selection(1..3, cx);
        assert_eq!(
            selection(input),
            TextSelection {
                anchor: position(0, 1),
                focus: position(0, 2)
            }
        );
        input.set_value(format!("{}猫😀", "a".repeat(255)), cx);
        input.set_selection(255..262, cx);
        assert_eq!(
            selection(input),
            TextSelection {
                anchor: position(1, 0),
                focus: position(1, 2)
            }
        );
    });
    app.quit();
}

#[test]
fn password_selection_exports_no_text_runs_or_cleartext_even_after_reveal_and_edits() {
    use gpui::{Element, EntityInputHandler};
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let input = app.new(|cx| Input::new("secret猫", cx).password());
    app.add_empty_window().update(|window, cx| {
        input.update(cx, |input, cx| {
            for visible in [false, true] {
                input.password_visible = visible;
                input.set_selection(0..6, cx);
                input.replace_text_in_range(None, "private😀", window, cx);
                assert!(input.accessible_text_runs().is_empty());
                let element = input.render(window, cx).into_element();
                let mut root = Node::new(gpui::Role::PasswordInput);
                element.write_a11y_info(&mut root);
                assert_eq!(root.value(), None);
                assert_eq!(root.text_selection(), None);
                assert!(root.children().is_empty());
            }
        });
    });
    app.quit();
}
