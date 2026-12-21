use gpui::{
    Context, Entity, FocusHandle, Render, TestAppContext, VisualTestContext, Window, actions, div,
    prelude::*, px, size,
};
use liora_components::{CommandPalette, CommandPaletteCommand, PortalLayer, init_liora};
use std::{
    cell::{Cell, RefCell},
    error::Error,
    rc::Rc,
};

actions!(palette_dispatch, [ActivateCommand]);

struct Host {
    palette: Entity<CommandPalette>,
    focus: FocusHandle,
    activations: Rc<Cell<usize>>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let activations = self.activations.clone();
        div()
            .size_full()
            .track_focus(&self.focus)
            .on_action(move |_: &ActivateCommand, _, _| {
                activations.set(activations.get() + 1);
            })
            .child(self.palette.clone())
            .child(PortalLayer)
    }
}

fn redraw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

fn open_palette(window: &mut VisualTestContext, palette: &Entity<CommandPalette>) {
    window.update(|window, cx| {
        palette.update(cx, |palette, cx| palette.open(window, cx));
    });
    redraw(window);
}

fn active_id(window: &mut VisualTestContext, palette: &Entity<CommandPalette>) -> Option<String> {
    window.update(|_, cx| {
        palette
            .read(cx)
            .active_command_id()
            .map(|id| id.as_str().to_owned())
    })
}

fn is_open(window: &mut VisualTestContext, palette: &Entity<CommandPalette>) -> bool {
    window.update(|_, cx| palette.read(cx).is_open())
}

fn focused(window: &mut VisualTestContext) -> Option<FocusHandle> {
    window.update(|window, cx| window.focused(cx))
}

#[test]
fn palette_dispatches_commands_navigates_and_restores_focus_on_cancel() -> Result<(), Box<dyn Error>>
{
    let mut app = TestAppContext::single();
    app.update(init_liora);
    app.update(|cx| {
        let bindings = cx.key_bindings();
        let bindings = bindings.borrow();
        assert_eq!(
            bindings
                .bindings_for_action(&liora_components::CommandPaletteEscape)
                .count(),
            1
        );
    });

    let activations = Rc::new(Cell::new(0));
    let callbacks = Rc::new(Cell::new(0));
    let callback_count = callbacks.clone();
    let callback_ids = Rc::new(RefCell::new(Vec::new()));
    let executed_ids = callback_ids.clone();
    let disabled_ids = callback_ids.clone();
    let palette = app.update(|cx| {
        CommandPalette::entity(
            vec![
                CommandPaletteCommand::new("activate", "Activate").with_action(ActivateCommand),
                CommandPaletteCommand::new("disabled", "Disabled")
                    .disabled(true)
                    .on_execute(move |id, _, _| {
                        disabled_ids.borrow_mut().push(id.as_str().to_owned());
                    }),
                CommandPaletteCommand::new("callback", "Callback").on_execute(move |id, _, _| {
                    callback_count.set(callback_count.get() + 1);
                    executed_ids.borrow_mut().push(id.as_str().to_owned());
                }),
            ],
            cx,
        )
    });
    let host_focus = app.update(|cx| cx.focus_handle());
    let handle = app.open_window(size(px(640.0), px(480.0)), {
        let palette = palette.clone();
        let host_focus = host_focus.clone();
        let activations = activations.clone();
        move |_, _| Host {
            palette,
            focus: host_focus,
            activations,
        }
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);

    redraw(&mut window);
    window.update(|window, cx| window.focus(&host_focus, cx));
    redraw(&mut window);
    assert_eq!(focused(&mut window), Some(host_focus.clone()));

    open_palette(&mut window, &palette);
    assert!(is_open(&mut window, &palette));
    assert_ne!(focused(&mut window), Some(host_focus.clone()));
    assert_eq!(
        active_id(&mut window, &palette).as_deref(),
        Some("activate")
    );
    window.simulate_keystrokes("enter");
    redraw(&mut window);
    assert_eq!(activations.get(), 1);
    assert_eq!(callbacks.get(), 0);
    assert!(callback_ids.borrow().is_empty());
    assert!(!is_open(&mut window, &palette));
    assert_eq!(focused(&mut window), Some(host_focus.clone()));

    open_palette(&mut window, &palette);
    assert!(is_open(&mut window, &palette));
    window.simulate_keystrokes("down");
    assert_eq!(
        active_id(&mut window, &palette).as_deref(),
        Some("callback")
    );
    window.simulate_keystrokes("up");
    assert_eq!(
        active_id(&mut window, &palette).as_deref(),
        Some("activate")
    );
    window.simulate_keystrokes("down");
    assert_eq!(
        active_id(&mut window, &palette).as_deref(),
        Some("callback")
    );
    window.simulate_keystrokes("enter");
    redraw(&mut window);
    assert_eq!(callbacks.get(), 1);
    assert_eq!(
        callback_ids.borrow().as_slice(),
        &[String::from("callback")]
    );
    assert!(!is_open(&mut window, &palette));
    assert_eq!(focused(&mut window), Some(host_focus.clone()));

    open_palette(&mut window, &palette);
    assert!(is_open(&mut window, &palette));
    window.simulate_keystrokes("down");
    assert_eq!(
        active_id(&mut window, &palette).as_deref(),
        Some("callback")
    );
    window.simulate_keystrokes("escape");
    redraw(&mut window);
    assert_eq!(callbacks.get(), 1);
    assert!(!is_open(&mut window, &palette));
    assert_eq!(focused(&mut window), Some(host_focus.clone()));

    callback_ids.borrow_mut().clear();
    open_palette(&mut window, &palette);
    let search_focus = focused(&mut window).ok_or("palette search should have focus")?;
    assert_ne!(search_focus, host_focus);
    window.simulate_input("Disabled");
    redraw(&mut window);
    assert_eq!(active_id(&mut window, &palette), None);
    for key in ["down", "up", "enter"] {
        window.simulate_keystrokes(key);
        redraw(&mut window);
        assert_eq!(active_id(&mut window, &palette), None);
        assert!(is_open(&mut window, &palette));
        assert_eq!(focused(&mut window), Some(search_focus.clone()));
        assert_eq!(activations.get(), 1);
        assert_eq!(callbacks.get(), 1);
        assert!(callback_ids.borrow().is_empty());
    }

    window.simulate_keystrokes("ctrl-a");
    window.simulate_input("Callback");
    redraw(&mut window);
    assert_eq!(
        active_id(&mut window, &palette).as_deref(),
        Some("callback")
    );
    assert!(is_open(&mut window, &palette));
    assert_eq!(focused(&mut window), Some(search_focus));
    assert!(callback_ids.borrow().is_empty());
    window.simulate_keystrokes("enter");
    redraw(&mut window);
    assert_eq!(activations.get(), 1);
    assert_eq!(callbacks.get(), 2);
    assert_eq!(callback_ids.borrow().as_slice(), ["callback"]);
    assert!(!is_open(&mut window, &palette));
    assert_eq!(focused(&mut window), Some(host_focus));
    app.quit();
    Ok(())
}
