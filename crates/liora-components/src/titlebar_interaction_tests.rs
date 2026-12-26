use super::*;
use gpui::{
    Context, Entity, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, PlatformInput, Render,
    TestAppContext, VisualTestContext, Window, div, px, size,
};
use std::{cell::Cell, error::Error, rc::Rc};

struct Host {
    controls: bool,
    position: WindowControlsPosition,
    calls: Rc<Cell<usize>>,
    custom: bool,
    remove: bool,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let calls = self.calls.clone();
        let remove = self.remove;
        let mut titlebar = TitleBar::new()
            .draggable(false)
            .window_controls(self.controls)
            .window_controls_position(self.position);
        if self.custom {
            titlebar = titlebar.on_close(move |window, _| {
                calls.set(calls.get() + 1);
                if remove {
                    window.remove_window();
                }
            });
        }
        div().size_full().child(
            div()
                .w_full()
                .debug_selector(|| "titlebar-host".into())
                .child(titlebar),
        )
    }
}

fn open(
    position: WindowControlsPosition,
    controls: bool,
    calls: Rc<Cell<usize>>,
    custom: bool,
    remove: bool,
) -> (TestAppContext, gpui::WindowHandle<Host>, VisualTestContext) {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let handle = app.open_window(size(px(640.0), px(480.0)), move |_, _| Host {
        controls,
        position,
        calls,
        custom,
        remove,
    });
    let window = VisualTestContext::from_window(handle.into(), &app);
    (app, handle, window)
}

fn draw(window: &mut VisualTestContext) {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

fn close_bounds(
    window: &mut VisualTestContext,
) -> Result<gpui::Bounds<gpui::Pixels>, Box<dyn Error>> {
    window
        .debug_bounds("liora-window-frame-close")
        .ok_or_else(|| "close control should be painted".into())
}

fn key(window: &mut VisualTestContext, name: &str, down: bool) -> Result<(), Box<dyn Error>> {
    window.update(|window, cx| {
        let keystroke = Keystroke::parse_with_os(name, cx.platform_info().os)?;
        window.dispatch_event(
            if down {
                PlatformInput::KeyDown(KeyDownEvent {
                    keystroke,
                    is_held: false,
                    prefer_character_input: false,
                })
            } else {
                PlatformInput::KeyUp(KeyUpEvent { keystroke })
            },
            cx,
        );
        window.draw(cx).clear(cx);
        Ok(())
    })
}

fn host(
    app: &TestAppContext,
    handle: gpui::WindowHandle<Host>,
) -> Result<Entity<Host>, Box<dyn Error>> {
    Ok(handle.entity(app)?)
}

#[test]
fn default_close_removes_window() -> Result<(), Box<dyn Error>> {
    let calls = Rc::new(Cell::new(0));
    let (app, handle, mut window) = open(
        WindowControlsPosition::Right,
        true,
        calls.clone(),
        false,
        false,
    );
    draw(&mut window);
    let close = close_bounds(&mut window)?;
    window.simulate_click(close.center(), gpui::Modifiers::none());
    assert!(!app.windows().contains(&handle.into()));
    Ok(())
}

#[test]
fn custom_close_requires_host_removal() -> Result<(), Box<dyn Error>> {
    let calls = Rc::new(Cell::new(0));
    let (mut app, handle, mut window) = open(
        WindowControlsPosition::Right,
        true,
        calls.clone(),
        true,
        false,
    );
    draw(&mut window);
    let close = close_bounds(&mut window)?;
    window.simulate_click(close.center(), gpui::Modifiers::none());
    assert_eq!(calls.get(), 1);
    assert!(app.windows().contains(&handle.into()));
    host(&app, handle)?.update(&mut app, |host, cx| {
        host.remove = true;
        cx.notify();
    });
    draw(&mut window);
    window.simulate_click(close.center(), gpui::Modifiers::none());
    assert_eq!(calls.get(), 2);
    assert!(!app.windows().contains(&handle.into()));
    Ok(())
}

#[test]
fn controls_layout_and_keyboard_release() -> Result<(), Box<dyn Error>> {
    for position in [WindowControlsPosition::Left, WindowControlsPosition::Right] {
        for key_name in ["enter", "space"] {
            let calls = Rc::new(Cell::new(0));
            let (app, handle, mut window) = open(position, true, calls.clone(), true, false);
            draw(&mut window);
            let close = close_bounds(&mut window)?;
            let host_bounds = window
                .debug_bounds("titlebar-host")
                .ok_or("titlebar host should have bounds")?;
            if position == WindowControlsPosition::Left {
                assert!(close.left() < host_bounds.left() + host_bounds.size.width / 2.0);
            } else {
                assert!(close.left() > host_bounds.left() + host_bounds.size.width / 2.0);
            }
            window.simulate_click(close.center(), gpui::Modifiers::none());
            assert_eq!(calls.get(), 1);
            calls.set(0);
            key(&mut window, key_name, true)?;
            assert_eq!(calls.get(), 0);
            key(&mut window, key_name, false)?;
            assert_eq!(calls.get(), 1);
            key(&mut window, key_name, false)?;
            assert_eq!(calls.get(), 1);
            assert!(app.windows().contains(&handle.into()));
        }
    }
    Ok(())
}

#[test]
fn hidden_controls_remove_old_hit_area() -> Result<(), Box<dyn Error>> {
    let calls = Rc::new(Cell::new(0));
    let (mut app, handle, mut window) = open(
        WindowControlsPosition::Right,
        true,
        calls.clone(),
        true,
        false,
    );
    draw(&mut window);
    let old_close = close_bounds(&mut window)?;
    host(&app, handle)?.update(&mut app, |host, cx| {
        host.controls = false;
        cx.notify();
    });
    draw(&mut window);
    assert!(window.debug_bounds("liora-window-frame-close").is_none());
    window.simulate_click(old_close.center(), gpui::Modifiers::none());
    assert_eq!(calls.get(), 0);
    assert!(app.windows().contains(&handle.into()));
    Ok(())
}

#[test]
fn rerender_uses_latest_callback() -> Result<(), Box<dyn Error>> {
    let old_calls = Rc::new(Cell::new(0));
    let new_calls = Rc::new(Cell::new(0));
    let (mut app, handle, mut window) = open(
        WindowControlsPosition::Right,
        true,
        old_calls.clone(),
        true,
        false,
    );
    draw(&mut window);
    let close = close_bounds(&mut window)?;
    window.simulate_click(close.center(), gpui::Modifiers::none());
    assert_eq!(old_calls.get(), 1);
    host(&app, handle)?.update(&mut app, |host, cx| {
        host.calls = new_calls.clone();
        cx.notify();
    });
    draw(&mut window);
    window.simulate_click(close.center(), gpui::Modifiers::none());
    assert_eq!(old_calls.get(), 1);
    assert_eq!(new_calls.get(), 1);
    Ok(())
}
