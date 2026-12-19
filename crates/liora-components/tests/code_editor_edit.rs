use gpui::{
    AppContext, Context, Entity, Focusable, IntoElement, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px,
};
use liora_components::{CodeEditor, init_liora};
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

struct CodeEditorHost {
    editor: Entity<CodeEditor>,
}

impl Render for CodeEditorHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(420.0))
            .debug_selector(|| "code-editor-host".into())
            .child(self.editor.clone())
    }
}

fn draw_frame(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

#[test]
fn public_pointer_and_keyboard_edit_tracks_value_and_exact_change_callbacks() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);

    let changes = Rc::new(RefCell::new(Vec::<String>::new()));
    let callback_changes = changes.clone();
    let editor = app.new(|cx| {
        CodeEditor::new("alpha\nbeta", cx)
            .header(false)
            .status_bar(false)
            .line_numbers(false)
            .diagnostics_panel(false)
            .completions_panel(false)
            .hover_panel(false)
            .scrollbar(false)
            .cursor_blink(false)
            .rows(2)
            .width(px(420.0))
            .on_change(move |value, _| {
                callback_changes.borrow_mut().push(value.to_owned());
            })
    });
    let root = editor.clone();
    let handle = app.add_window(move |_, _| CodeEditorHost { editor: root });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    draw_frame(&mut window);
    window.run_until_parked();
    draw_frame(&mut window);

    let host = window
        .debug_bounds("code-editor-host")
        .ok_or("missing code editor host bounds")?;
    let click_point = point(host.left() + px(20.0), host.top() + px(36.0));
    window.simulate_click(click_point, Modifiers::none());
    draw_frame(&mut window);
    window.update(|window, cx| {
        assert!(
            editor.read(cx).focus_handle(cx).is_focused(window),
            "pointer click inside the editor must focus its focus handle"
        );
    });
    assert_eq!(
        editor
            .read_with(&app, |editor, _| editor.cursor_point())
            .row,
        1,
        "pointer click must place the caret on the clicked second row"
    );

    window.simulate_keystrokes("end");
    window.simulate_input("_one");
    draw_frame(&mut window);
    assert_eq!(
        editor.read_with(&app, |editor, cx| editor.value(cx).to_string()),
        "alpha\nbeta_one"
    );
    assert_eq!(
        editor.read_with(&app, |editor, _| editor.cursor_point()),
        liora_components::CodePoint::new(1, 8)
    );

    window.simulate_keystrokes("enter");
    window.simulate_input("two");
    draw_frame(&mut window);
    assert_eq!(
        editor.read_with(&app, |editor, cx| editor.value(cx).to_string()),
        "alpha\nbeta_one\ntwo"
    );
    assert_eq!(
        editor.read_with(&app, |editor, _| editor.cursor_point()),
        liora_components::CodePoint::new(2, 3)
    );

    window.simulate_keystrokes("backspace");
    draw_frame(&mut window);
    assert_eq!(
        editor.read_with(&app, |editor, cx| editor.value(cx).to_string()),
        "alpha\nbeta_one\ntw"
    );

    window.simulate_keystrokes("ctrl-a");
    window.simulate_input("done");
    draw_frame(&mut window);
    assert_eq!(
        editor.read_with(&app, |editor, cx| editor.value(cx).to_string()),
        "done"
    );
    assert_eq!(
        editor.read_with(&app, |editor, _| editor.cursor_point()),
        liora_components::CodePoint::new(0, 4)
    );
    assert_eq!(
        changes
            .borrow()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec![
            "alpha\nbeta_",
            "alpha\nbeta_o",
            "alpha\nbeta_on",
            "alpha\nbeta_one",
            "alpha\nbeta_one\n",
            "alpha\nbeta_one\nt",
            "alpha\nbeta_one\ntw",
            "alpha\nbeta_one\ntwo",
            "alpha\nbeta_one\ntw",
            "d",
            "do",
            "don",
            "done",
        ],
        "each committed edit event must invoke on_change once with the exact current buffer"
    );
    app.quit();
    Ok(())
}

#[test]
fn public_read_only_editor_keeps_pointer_focus_and_rejects_keyboard_edits() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);

    let changes = Rc::new(RefCell::new(Vec::<String>::new()));
    let callback_changes = changes.clone();
    let editor = app.new(|cx| {
        CodeEditor::new("alpha\nbeta", cx)
            .read_only(true)
            .header(false)
            .status_bar(false)
            .line_numbers(false)
            .diagnostics_panel(false)
            .completions_panel(false)
            .hover_panel(false)
            .scrollbar(false)
            .cursor_blink(false)
            .rows(2)
            .width(px(420.0))
            .on_change(move |value, _| {
                callback_changes.borrow_mut().push(value.to_owned());
            })
    });
    let root = editor.clone();
    let handle = app.add_window(move |_, _| CodeEditorHost { editor: root });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, _| window.activate_window());
    draw_frame(&mut window);

    let host = window
        .debug_bounds("code-editor-host")
        .ok_or("missing code editor host bounds")?;
    window.simulate_click(
        point(host.left() + px(20.0), host.top() + px(36.0)),
        Modifiers::none(),
    );
    draw_frame(&mut window);
    window.update(|window, cx| {
        assert!(editor.read(cx).focus_handle(cx).is_focused(window));
    });
    window.simulate_keystrokes("end");
    window.simulate_input("_blocked");
    window.simulate_keystrokes("enter");
    window.simulate_keystrokes("backspace");
    draw_frame(&mut window);

    assert_eq!(
        editor.read_with(&app, |editor, cx| editor.value(cx).to_string()),
        "alpha\nbeta",
        "a focused read-only editor must not accept keyboard text or edit commands"
    );
    assert!(
        changes.borrow().is_empty(),
        "rejected read-only edits must not invoke on_change"
    );
    app.quit();
    Ok(())
}
