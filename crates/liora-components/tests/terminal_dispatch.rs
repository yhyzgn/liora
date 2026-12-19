use gpui::{
    Context, Entity, IntoElement, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext,
    Window, div, point, prelude::*, px, size,
};
use liora_components::{Terminal, TerminalEvent, TerminalSize, init_liora};
use std::{cell::RefCell, error::Error, rc::Rc};

type TestResult = Result<(), Box<dyn Error>>;

struct TerminalHost(Entity<Terminal>);

impl Render for TerminalHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.0.clone())
    }
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

#[test]
fn terminal_public_output_input_and_resize_contract() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(init_liora);
    let events = Rc::new(RefCell::new(Vec::<TerminalEvent>::new()));
    let (terminal, _subscription) = app.update(|cx| {
        let terminal = cx.new(|cx| Terminal::new(TerminalSize::new(3, 20).unwrap(), 20, cx));
        let log = events.clone();
        let subscription = cx.subscribe(&terminal, move |_, event, _| {
            log.borrow_mut().push(event.clone())
        });
        (terminal, subscription)
    });
    let host_terminal = terminal.clone();
    let handle = app.open_window(size(px(240.0), px(100.0)), move |_, _| {
        TerminalHost(host_terminal)
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);

    app.update(|cx| {
        terminal.update(cx, |terminal, cx| {
            terminal.process_output(b"one\r\ntwo\r\nthree\r\nfour", cx);
            assert_eq!(terminal.visible_text(), "two\nthree\nfour");
            assert_eq!(terminal.scrollback_len(), 1);
            assert!(!terminal.is_alternate_screen());
        });
    });
    draw(&mut window);

    // A non-selection Ctrl-C is process input; clipboard copy is not.
    window.simulate_click(point(px(1.0), px(1.0)), Modifiers::none());
    assert!(window.update(|window, cx| terminal.read(cx).focus_handle(cx).is_focused(window)));
    window.update(|window, cx| window.dispatch_keystroke(Keystroke::parse("ctrl-c").unwrap(), cx));
    assert_eq!(
        events
            .borrow()
            .iter()
            .filter_map(|event| match event {
                TerminalEvent::InputBytes(bytes) => Some(bytes.clone()),
                TerminalEvent::Resized(_) => None,
            })
            .collect::<Vec<_>>(),
        vec![vec![0x03]],
    );

    app.update(|cx| {
        terminal.update(cx, |terminal, cx| {
            terminal.resize(TerminalSize::new(3, 20).unwrap(), cx);
            terminal.resize(TerminalSize::new(4, 24).unwrap(), cx);
        });
    });
    assert_eq!(
        events
            .borrow()
            .iter()
            .filter(|event| matches!(event, TerminalEvent::Resized(_)))
            .count(),
        1,
    );
    assert_eq!(
        app.update(|cx| terminal.read(cx).size()),
        TerminalSize::new(4, 24).unwrap()
    );
    app.quit();
    Ok(())
}
