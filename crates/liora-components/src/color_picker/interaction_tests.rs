use super::ColorPicker;
use crate::PortalLayer;
use gpui::{
    AppContext, Bounds, Context, Entity, IntoElement, Modifiers, Pixels, Point, Render,
    SharedString, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size,
};
use std::{
    cell::{Cell, RefCell},
    error::Error,
    io,
    rc::Rc,
};

type TestResult = Result<(), Box<dyn Error>>;

gpui::actions!(picker_test, [ParentEscape]);

struct Surface {
    picker: Entity<ColorPicker>,
    escapes: Rc<Cell<usize>>,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let escapes = self.escapes.clone();
        div()
            .on_action(move |_: &ParentEscape, _, _| escapes.set(escapes.get() + 1))
            .relative()
            .size_full()
            .child(self.picker.clone())
            .child(PortalLayer)
    }
}

struct Mounted {
    app: TestAppContext,
    picker: Entity<ColorPicker>,
    window: VisualTestContext,
    changes: Rc<RefCell<Vec<SharedString>>>,
    escapes: Rc<Cell<usize>>,
}

impl Mounted {
    fn new(configure: impl FnOnce(ColorPicker) -> ColorPicker) -> Self {
        let mut app = TestAppContext::single();
        app.update(|cx| {
            cx.bind_keys([gpui::KeyBinding::new("escape", ParentEscape, None)]);
            crate::init_liora(cx);
        });
        let escapes = Rc::new(Cell::new(0));
        let changes = Rc::new(RefCell::new(Vec::new()));
        let changes_for_callback = changes.clone();
        let picker = app.new(|_| {
            configure(ColorPicker::new("#409EFF").id("escape-color-picker"))
                .on_change(move |value, _, _| changes_for_callback.borrow_mut().push(value))
        });
        let handle = app.open_window(size(px(500.0), px(450.0)), {
            let picker = picker.clone();
            let escapes = escapes.clone();
            move |_, _| Surface { picker, escapes }
        });
        let window = VisualTestContext::from_window(handle.into(), &app);
        let mut mounted = Self {
            app,
            picker,
            window,
            changes,
            escapes,
        };
        mounted.draw();
        mounted
    }

    fn draw(&mut self) {
        self.window.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn trigger(&self) -> Result<Bounds<Pixels>, Box<dyn Error>> {
        self.picker
            .read_with(&self.app, |picker, _| picker.last_bounds)
            .ok_or_else(|| io::Error::other("ColorPicker trigger was not laid out").into())
    }

    fn bounds(&mut self, selector: &'static str) -> Result<Bounds<Pixels>, Box<dyn Error>> {
        self.window.debug_bounds(selector).ok_or_else(|| {
            io::Error::other(format!("Missing ColorPicker element: {selector}")).into()
        })
    }

    fn click(&mut self, position: Point<Pixels>) {
        self.window.simulate_click(position, Modifiers::none());
        self.draw();
    }

    fn open(&mut self) -> TestResult {
        let trigger = self.trigger()?;
        self.click(trigger.center());
        assert!(
            self.picker.read_with(&self.app, |picker, _| picker.is_open),
            "pointer activation must open the ColorPicker"
        );
        assert!(
            self.window
                .debug_bounds("escape-color-picker-panel")
                .is_some()
        );
        Ok(())
    }

    fn assert_closed(&mut self) {
        assert!(
            !self.picker.read_with(&self.app, |picker, _| picker.is_open),
            "ColorPicker must be closed"
        );
        assert!(
            self.window
                .debug_bounds("escape-color-picker-panel")
                .is_none()
        );
    }
}

#[test]
fn escape_closes_pointer_opened_picker_without_emitting_change() -> TestResult {
    let mut mounted = Mounted::new(|picker| picker);
    mounted.open()?;
    mounted.window.simulate_keystrokes("escape");
    mounted.draw();
    mounted.assert_closed();
    assert_eq!(
        mounted.escapes.get(),
        0,
        "picker dismissal must consume Escape"
    );
    mounted.window.simulate_keystrokes("escape");
    assert_eq!(mounted.escapes.get(), 1, "closed picker must yield Escape");
    assert!(
        mounted.changes.borrow().is_empty(),
        "dismissal must not change color"
    );
    mounted.app.quit();
    Ok(())
}

#[test]
fn escape_opt_out_keeps_pointer_opened_picker_open() -> TestResult {
    let mut mounted = Mounted::new(|picker| picker.close_on_escape(false));
    mounted.open()?;
    mounted.window.simulate_keystrokes("escape");
    mounted.draw();
    assert_eq!(
        mounted.escapes.get(),
        1,
        "opted-out picker must yield Escape"
    );
    assert!(
        mounted
            .picker
            .read_with(&mounted.app, |picker, _| picker.is_open)
    );
    assert!(
        mounted
            .window
            .debug_bounds("escape-color-picker-panel")
            .is_some()
    );
    assert!(mounted.changes.borrow().is_empty());
    mounted.app.quit();
    Ok(())
}

#[test]
fn disabled_trigger_ignores_pointer_but_enabled_trigger_opens_at_same_position() -> TestResult {
    let mut disabled = Mounted::new(|picker| picker.disabled(true));
    let trigger = disabled.trigger()?;
    disabled.click(trigger.center());
    disabled.assert_closed();
    assert!(disabled.changes.borrow().is_empty());
    assert!(
        disabled
            .window
            .update(|window, cx| window.focused(cx))
            .is_none()
    );
    disabled.app.quit();

    let mut enabled = Mounted::new(|picker| picker);
    assert_eq!(enabled.trigger()?, trigger);
    enabled.click(trigger.center());
    assert!(
        enabled
            .picker
            .read_with(&enabled.app, |picker, _| picker.is_open)
    );
    assert!(
        enabled
            .window
            .debug_bounds("escape-color-picker-panel")
            .is_some()
    );
    assert!(
        enabled
            .window
            .update(|window, cx| window.focused(cx))
            .is_some()
    );
    assert!(enabled.changes.borrow().is_empty());
    enabled.app.quit();
    Ok(())
}

#[test]
fn preset_selection_emits_once_and_repeated_selection_only_closes() -> TestResult {
    let mut mounted = Mounted::new(|picker| picker.presets(["#f00"]));
    mounted.open()?;
    let preset = mounted.bounds("escape-color-picker-preset-0")?;
    mounted.click(preset.center());
    mounted.assert_closed();
    assert_eq!(
        mounted
            .picker
            .read_with(&mounted.app, |picker, _| picker.value.clone()),
        "#FF0000"
    );
    assert_eq!(
        mounted.changes.borrow().as_slice(),
        &[SharedString::from("#FF0000")]
    );
    mounted.draw();
    mounted.draw();
    assert_eq!(mounted.changes.borrow().len(), 1);

    mounted.open()?;
    let preset = mounted.bounds("escape-color-picker-preset-0")?;
    mounted.click(preset.center());
    mounted.assert_closed();
    assert_eq!(
        mounted.changes.borrow().as_slice(),
        &[SharedString::from("#FF0000")]
    );
    mounted.app.quit();
    Ok(())
}

#[test]
fn color_surfaces_update_from_measured_pointer_positions_and_keep_escape() -> TestResult {
    let mut mounted = Mounted::new(|picker| picker);
    mounted.open()?;
    let (hue, sv, alpha) = mounted.picker.read_with(&mounted.app, |picker, _| {
        (picker.hue_bounds, picker.sv_bounds, picker.alpha_bounds)
    });
    mounted.click(hue.ok_or("missing hue bar")?.center());
    mounted.click(sv.ok_or("missing saturation and value surface")?.center());
    assert_eq!(
        mounted.changes.borrow().as_slice(),
        &[SharedString::from("#408080")]
    );
    mounted.click(alpha.ok_or("missing alpha bar")?.center());
    mounted.picker.read_with(&mounted.app, |picker, _| {
        assert_eq!(picker.hue, 180.0);
        assert_eq!(picker.alpha, 0.5);
        assert_eq!(picker.value, "#408080");
        assert!(picker.is_open);
    });
    mounted.window.simulate_keystrokes("escape");
    mounted.draw();
    mounted.assert_closed();
    assert_eq!(mounted.escapes.get(), 0);
    mounted.app.quit();
    Ok(())
}

#[test]
fn panel_padding_click_stays_open_and_outside_click_dismisses_without_change() -> TestResult {
    let mut mounted = Mounted::new(|picker| picker);
    mounted.open()?;
    let panel = mounted.bounds("escape-color-picker-panel")?;
    mounted.click(point(panel.left() + px(6.0), panel.top() + px(6.0)));
    assert!(
        mounted
            .picker
            .read_with(&mounted.app, |picker, _| picker.is_open)
    );
    assert!(
        mounted
            .window
            .debug_bounds("escape-color-picker-panel")
            .is_some()
    );
    mounted.click(point(px(480.0), px(430.0)));
    mounted.assert_closed();
    assert_eq!(
        mounted
            .picker
            .read_with(&mounted.app, |picker, _| picker.value.clone()),
        "#409EFF"
    );
    assert!(mounted.changes.borrow().is_empty());
    mounted.app.quit();
    Ok(())
}

#[test]
fn outside_click_opt_out_keeps_picker_open_without_change() -> TestResult {
    let mut mounted = Mounted::new(|picker| picker.close_on_click_outside(false));
    mounted.open()?;
    mounted.click(point(px(480.0), px(430.0)));
    assert!(
        mounted
            .picker
            .read_with(&mounted.app, |picker, _| picker.is_open)
    );
    assert!(
        mounted
            .window
            .debug_bounds("escape-color-picker-panel")
            .is_some()
    );
    assert_eq!(
        mounted
            .picker
            .read_with(&mounted.app, |picker, _| picker.value.clone()),
        "#409EFF"
    );
    assert!(mounted.changes.borrow().is_empty());
    mounted.app.quit();
    Ok(())
}

#[test]
fn keyboard_focus_activation_opens_picker_and_escape_returns_to_trigger() -> TestResult {
    fn activate(mounted: &mut Mounted, key: &str) -> TestResult {
        let os = mounted.app.read(|cx| cx.platform_info().os);
        let keystroke = gpui::Keystroke::parse_with_os(key, os)
            .map_err(|_| io::Error::other(format!("invalid test keystroke {key}")))?;
        mounted.window.simulate_keystrokes(key);
        mounted.window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
        });
        mounted.draw();
        Ok(())
    }

    let mut mounted = Mounted::new(|picker| picker);
    mounted.window.update(|window, _| window.activate_window());
    mounted.window.simulate_keystrokes("tab");
    mounted.draw();
    assert!(
        mounted
            .window
            .update(|window, cx| window.focused(cx))
            .is_some(),
        "Tab should focus the enabled trigger"
    );
    activate(&mut mounted, "enter")?;
    assert!(
        mounted
            .picker
            .read_with(&mounted.app, |picker, _| picker.is_open),
        "Enter on the focused trigger should open the picker"
    );
    assert!(
        mounted
            .window
            .debug_bounds("escape-color-picker-panel")
            .is_some()
    );
    mounted.window.simulate_keystrokes("escape");
    mounted.draw();
    mounted.assert_closed();
    assert_eq!(
        mounted.escapes.get(),
        0,
        "Escape must close and be consumed"
    );
    assert!(
        mounted
            .window
            .update(|window, cx| window.focused(cx))
            .is_some(),
        "Escape should keep focus on the trigger"
    );
    activate(&mut mounted, "space")?;
    assert!(
        mounted
            .picker
            .read_with(&mounted.app, |picker, _| picker.is_open),
        "Space on the focused trigger should reopen the picker"
    );
    assert!(mounted.changes.borrow().is_empty());
    mounted.app.quit();
    Ok(())
}

#[test]
fn secondary_pointer_click_does_not_toggle_picker() -> TestResult {
    let mut mounted = Mounted::new(|picker| picker);
    let trigger = mounted.trigger()?;

    mounted.window.simulate_mouse_down(
        trigger.center(),
        gpui::MouseButton::Right,
        Modifiers::none(),
    );
    mounted.window.simulate_mouse_up(
        trigger.center(),
        gpui::MouseButton::Right,
        Modifiers::none(),
    );
    mounted.draw();
    mounted.assert_closed();
    assert!(mounted.changes.borrow().is_empty());

    mounted.click(trigger.center());
    assert!(
        mounted
            .picker
            .read_with(&mounted.app, |picker, _| picker.is_open),
        "left-clicking the same trigger should open the picker"
    );
    assert!(
        mounted
            .window
            .debug_bounds("escape-color-picker-panel")
            .is_some()
    );
    assert!(mounted.changes.borrow().is_empty());
    mounted.app.quit();
    Ok(())
}
