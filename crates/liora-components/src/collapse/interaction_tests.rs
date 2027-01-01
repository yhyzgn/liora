use crate::{Button, Collapse};
use gpui::{
    Context, Entity, FocusHandle, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, PlatformInput, Render, TestAppContext, VisualTestContext, Window, WindowHandle,
    div, prelude::*, px,
};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
    time::Duration,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Surface {
    collapse: Option<Entity<Collapse>>,
    collapse_scope: FocusHandle,
    boundary_clicks: Rc<Cell<usize>>,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.boundary_clicks.clone();
        div()
            .flex()
            .flex_col()
            .w(px(400.0))
            .child(Button::new("Before").id("collapse-before"))
            .child(
                div()
                    .track_focus(&self.collapse_scope)
                    .debug_selector(|| "collapse-region".into())
                    .child(
                        self.collapse
                            .clone()
                            .map(|collapse| collapse.into_any_element())
                            .unwrap_or_else(|| div().into_any_element()),
                    ),
            )
            .child(
                Button::new("After")
                    .id("collapse-after")
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            )
    }
}

struct Mounted {
    app: TestAppContext,
    handle: WindowHandle<Surface>,
    window: VisualTestContext,
    collapse_scope: FocusHandle,
    content_calls: [Rc<Cell<usize>>; 2],
    body_clicks: Rc<Cell<usize>>,
    boundary_clicks: Rc<Cell<usize>>,
    collapse_lifetime: Weak<()>,
}

impl Mounted {
    fn new(accordion: bool) -> Self {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let content_calls = [Rc::new(Cell::new(0)), Rc::new(Cell::new(0))];
        let body_clicks = Rc::new(Cell::new(0));
        let boundary_clicks = Rc::new(Cell::new(0));
        let collapse_lifetime = Rc::new(());
        let collapse_lifetime_weak = Rc::downgrade(&collapse_lifetime);
        let collapse_scope = app.update(|cx| cx.focus_handle());
        let handle = app.add_window({
            let content_calls = content_calls.clone();
            let body_clicks = body_clicks.clone();
            let boundary_clicks = boundary_clicks.clone();
            let collapse_scope = collapse_scope.clone();
            let collapse_lifetime = collapse_lifetime.clone();
            move |_, cx| {
                let collapse = cx.new(|_| {
                    let mut collapse = Collapse::new().id("collapse-keyboard");
                    if accordion {
                        collapse = collapse.accordion();
                    }
                    for (index, name) in ["first", "second"].into_iter().enumerate() {
                        let calls = content_calls[index].clone();
                        let clicks = body_clicks.clone();
                        let collapse_lifetime = collapse_lifetime.clone();
                        collapse = collapse.item(name, name, move |_, _| {
                            let _collapse_lifetime = collapse_lifetime.clone();
                            calls.set(calls.get() + 1);
                            let clicks = clicks.clone();
                            div()
                                .id(if index == 0 {
                                    "first-body"
                                } else {
                                    "second-body"
                                })
                                .debug_selector(move || {
                                    if index == 0 {
                                        "first-body"
                                    } else {
                                        "second-body"
                                    }
                                    .into()
                                })
                                .child(
                                    Button::new("Body action")
                                        .id(if index == 0 {
                                            "first-action"
                                        } else {
                                            "second-action"
                                        })
                                        .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
                                )
                        });
                    }
                    collapse
                });
                Surface {
                    collapse: Some(collapse),
                    collapse_scope,
                    boundary_clicks,
                }
            }
        });
        let window = VisualTestContext::from_window(handle.into(), &app);
        let mut mounted = Self {
            app,
            handle,
            window,
            collapse_scope,
            content_calls,
            body_clicks,
            boundary_clicks,
            collapse_lifetime: collapse_lifetime_weak,
        };
        mounted.draw();
        mounted
    }

    fn draw(&mut self) {
        self.window.update(|window, cx| window.draw(cx));
    }

    fn key(&mut self, name: &str, down: bool, is_held: bool) -> TestResult {
        self.draw();
        self.window.update(|window, cx| -> TestResult {
            let keystroke = Keystroke::parse_with_os(name, cx.platform_info().os)?;
            let event = if down {
                PlatformInput::KeyDown(KeyDownEvent {
                    keystroke,
                    is_held,
                    prefer_character_input: false,
                })
            } else {
                PlatformInput::KeyUp(KeyUpEvent { keystroke })
            };
            window.dispatch_event(event, cx);
            Ok(())
        })?;
        self.draw();
        Ok(())
    }

    fn press(&mut self, name: &str) -> TestResult {
        self.key(name, true, false)?;
        self.key(name, false, false)
    }

    fn click(&mut self, selector: &'static str) -> TestResult {
        let bounds = self
            .window
            .debug_bounds(selector)
            .ok_or_else(|| std::io::Error::other(format!("rendered target missing: {selector}")))?;
        assert!(
            !bounds.is_empty(),
            "rendered target has no area: {selector}"
        );
        self.window
            .simulate_click(bounds.center(), Modifiers::none());
        self.draw();
        Ok(())
    }

    fn expanded(&mut self) -> [bool; 2] {
        ["first-body", "second-body"].map(|selector| self.window.debug_bounds(selector).is_some())
    }

    fn focused(&mut self) -> Option<FocusHandle> {
        self.window.update(|window, cx| window.focused(cx))
    }
}

#[test]
fn pointer_control_expands_public_content_and_dispatches_body_callback() -> TestResult {
    for accordion in [false, true] {
        let mut mounted = Mounted::new(accordion);
        assert_eq!(mounted.expanded(), [false, false]);
        assert_eq!(
            mounted.content_calls.each_ref().map(|calls| calls.get()),
            [0, 0]
        );
        let region = mounted
            .window
            .debug_bounds("collapse-region")
            .ok_or_else(|| std::io::Error::other("Collapse region missing"))?;
        assert!(region.size.height > px(0.0));
        let first = gpui::point(region.center().x, region.top() + region.size.height / 4.0);
        let second = gpui::point(
            region.center().x,
            region.bottom() - region.size.height / 4.0,
        );
        mounted.window.simulate_click(first, Modifiers::none());
        mounted.draw();
        assert_eq!(mounted.expanded(), [true, false]);
        assert!(mounted.content_calls[0].get() > 0);
        mounted.click("first-action")?;
        assert_eq!(mounted.body_clicks.get(), 1);
        mounted.window.simulate_click(first, Modifiers::none());
        mounted.draw();
        assert_eq!(mounted.expanded(), [false, false]);
        mounted.window.simulate_click(second, Modifiers::none());
        mounted.draw();
        assert_eq!(mounted.expanded(), [false, true]);
        assert!(mounted.content_calls[1].get() > 0);
        mounted.window.simulate_click(first, Modifiers::none());
        mounted.draw();
        assert_eq!(mounted.expanded(), [true, !accordion]);
        assert_eq!(mounted.boundary_clicks.get(), 0);
        mounted.app.quit();
    }
    Ok(())
}

fn tab_activation(accordion: bool, activation: &str) -> TestResult {
    let mut mounted = Mounted::new(accordion);
    mounted.click("collapse-before")?;
    let before = mounted.window.update(|window, cx| window.focused(cx));
    assert!(
        before.is_some(),
        "Before control must establish real native focus"
    );
    assert_eq!(mounted.expanded(), [false, false]);

    mounted.press("tab")?;
    let header_focus = mounted.window.update(|window, cx| window.focused(cx));
    let in_collapse = mounted
        .window
        .update(|window, cx| mounted.collapse_scope.contains_focused(window, cx));
    mounted.press(activation)?;
    let expanded = mounted.expanded();
    let content_called = mounted.content_calls[0].get() > 0;
    assert_eq!(
        (
            in_collapse,
            expanded,
            content_called,
            mounted.boundary_clicks.get()
        ),
        (true, [true, false], true, 0),
        "Tab then {activation} must reach and expand the first Collapse header, not activate After; accordion={accordion}, before={before:?}, after_tab={header_focus:?}"
    );
    assert_ne!(header_focus, before);
    assert_eq!(
        mounted.window.update(|window, cx| window.focused(cx)),
        header_focus
    );
    for modified in [format!("ctrl-{activation}"), format!("alt-{activation}")] {
        mounted.press(&modified)?;
        assert_eq!(mounted.expanded(), [true, false]);
    }
    mounted.key(activation, true, false)?;
    mounted.key(activation, true, true)?;
    mounted.key(activation, true, true)?;
    assert_eq!(
        mounted.expanded(),
        [true, false],
        "held key activated before release"
    );
    mounted.key(activation, false, false)?;
    assert_eq!(
        mounted.expanded(),
        [false, false],
        "held key must toggle once on release"
    );
    mounted.press("tab")?;
    let second_focus = mounted.window.update(|window, cx| window.focused(cx));
    assert_ne!(second_focus, header_focus);
    mounted.press(activation)?;
    assert_eq!(mounted.expanded(), [false, true]);
    mounted.press("shift-tab")?;
    assert_eq!(
        mounted.window.update(|window, cx| window.focused(cx)),
        header_focus
    );
    mounted.press(activation)?;
    assert_eq!(mounted.expanded(), [true, !accordion]);
    mounted.press("tab")?;
    mounted.press(activation)?;
    assert_eq!(mounted.body_clicks.get(), 1);
    assert_eq!(mounted.boundary_clicks.get(), 0);
    mounted.app.quit();
    Ok(())
}

#[test]
fn accordion_switch_removes_closed_body_from_tab_order_and_preserves_header_focus() -> TestResult {
    let mut mounted = Mounted::new(true);
    mounted.click("collapse-before")?;
    mounted.press("tab")?;
    let first_header = mounted
        .window
        .update(|window, cx| window.focused(cx))
        .ok_or("first Collapse header must hold focus")?;
    mounted.press("enter")?;
    mounted.press("tab")?;
    let first_body = mounted
        .window
        .update(|window, cx| window.focused(cx))
        .ok_or("first Collapse body action must hold focus")?;
    assert_ne!(first_body, first_header);
    mounted.press("tab")?;
    let second_header = mounted
        .window
        .update(|window, cx| window.focused(cx))
        .ok_or("second Collapse header must hold focus")?;
    assert_ne!(second_header, first_header);
    assert_ne!(second_header, first_body);
    mounted.press("enter")?;
    assert_eq!(mounted.expanded(), [false, true]);
    assert!(mounted.window.debug_bounds("first-action").is_none());
    let body_bounds = mounted
        .window
        .debug_bounds("second-action")
        .ok_or("second Collapse body action must be rendered")?;
    assert!(!body_bounds.is_empty());
    assert_eq!(
        mounted.window.update(|window, cx| window.focused(cx)),
        Some(second_header.clone())
    );
    assert_eq!(mounted.body_clicks.get(), 0);
    assert_eq!(mounted.boundary_clicks.get(), 0);
    mounted.press("shift-tab")?;
    assert_eq!(
        mounted.window.update(|window, cx| window.focused(cx)),
        Some(first_header)
    );
    mounted.press("tab")?;
    assert_eq!(
        mounted.window.update(|window, cx| window.focused(cx)),
        Some(second_header.clone())
    );
    mounted.press("tab")?;
    let second_body = mounted
        .window
        .update(|window, cx| window.focused(cx))
        .ok_or("second Collapse body action must hold focus")?;
    assert_ne!(second_body, second_header);
    assert_ne!(second_body, first_body);
    mounted.press("enter")?;
    assert_eq!(mounted.body_clicks.get(), 1);
    assert_eq!(mounted.boundary_clicks.get(), 0);
    assert_eq!(mounted.expanded(), [false, true]);
    mounted.app.quit();
    Ok(())
}

#[test]
fn pointer_removal_of_focused_body_cancels_space_and_keeps_header_focus() -> TestResult {
    for switch_panel in [false, true] {
        let mut mounted = Mounted::new(true);
        let closed = mounted
            .window
            .debug_bounds("collapse-region")
            .ok_or("closed Collapse region missing")?;
        let header_inset = closed.size.height / 4.0;
        mounted.click("collapse-before")?;
        mounted.press("tab")?;
        let first_header = mounted
            .window
            .update(|window, cx| window.focused(cx))
            .ok_or("first header must hold focus")?;
        mounted.press("tab")?;
        let second_header = mounted
            .window
            .update(|window, cx| window.focused(cx))
            .ok_or("second header must hold focus")?;
        assert_ne!(first_header, second_header);
        mounted.press("shift-tab")?;
        mounted.press("enter")?;
        assert_eq!(mounted.expanded(), [true, false]);
        mounted.press("tab")?;
        mounted.press("space")?;
        assert_eq!(mounted.body_clicks.get(), 1);
        mounted.key("space", true, false)?;
        assert_eq!(mounted.body_clicks.get(), 1);

        let open = mounted
            .window
            .debug_bounds("collapse-region")
            .ok_or("open Collapse region missing")?;
        let (y, target) = if switch_panel {
            (open.bottom() - header_inset, second_header)
        } else {
            (open.top() + header_inset, first_header)
        };
        mounted
            .window
            .simulate_click(gpui::point(open.center().x, y), Modifiers::none());
        mounted.draw();
        assert_eq!(mounted.expanded(), [false, switch_panel]);
        assert!(mounted.window.debug_bounds("first-action").is_none());
        assert_eq!(
            mounted.window.update(|window, cx| window.focused(cx)),
            Some(target.clone())
        );
        mounted.key("space", false, false)?;
        assert_eq!(mounted.expanded(), [false, switch_panel]);
        assert_eq!(mounted.body_clicks.get(), 1);
        assert_eq!(
            mounted.window.update(|window, cx| window.focused(cx)),
            Some(target)
        );

        if !switch_panel {
            mounted.press("enter")?;
            assert_eq!(mounted.expanded(), [true, false]);
        }
        mounted.press("tab")?;
        mounted.press("enter")?;
        assert_eq!(mounted.body_clicks.get(), 2);
        assert_eq!(mounted.boundary_clicks.get(), 0);
        mounted.app.quit();
    }
    Ok(())
}

#[test]
fn pointer_release_outside_and_cross_button_do_not_toggle() -> TestResult {
    let mut mounted = Mounted::new(false);
    let region = mounted
        .window
        .debug_bounds("collapse-region")
        .ok_or_else(|| std::io::Error::other("Collapse region missing"))?;
    let first = gpui::point(region.center().x, region.top() + region.size.height / 4.0);
    let outside = gpui::point(region.right() + px(30.0), region.bottom() + px(30.0));
    mounted
        .window
        .simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
    mounted.draw();
    assert_eq!(mounted.expanded(), [false, false]);
    mounted
        .window
        .simulate_mouse_move(outside, Some(MouseButton::Left), Modifiers::none());
    mounted
        .window
        .simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
    mounted.draw();
    assert_eq!(mounted.expanded(), [false, false]);
    mounted
        .window
        .simulate_mouse_down(first, MouseButton::Left, Modifiers::none());
    mounted
        .window
        .simulate_mouse_down(first, MouseButton::Right, Modifiers::none());
    mounted
        .window
        .simulate_mouse_up(first, MouseButton::Right, Modifiers::none());
    mounted
        .window
        .simulate_mouse_up(first, MouseButton::Left, Modifiers::none());
    mounted.draw();
    assert_eq!(mounted.expanded(), [false, false]);
    mounted.window.simulate_click(first, Modifiers::none());
    mounted.draw();
    assert_eq!(mounted.expanded(), [true, false]);
    mounted.app.quit();
    Ok(())
}

#[test]
fn secondary_pointer_click_does_not_toggle_collapse() -> TestResult {
    let mut mounted = Mounted::new(false);
    let region = mounted
        .window
        .debug_bounds("collapse-region")
        .ok_or_else(|| std::io::Error::other("Collapse region missing"))?;
    let first = gpui::point(region.center().x, region.top() + region.size.height / 4.0);

    mounted
        .window
        .simulate_mouse_down(first, MouseButton::Right, Modifiers::none());
    mounted
        .window
        .simulate_mouse_up(first, MouseButton::Right, Modifiers::none());
    mounted.draw();

    assert_eq!(mounted.expanded(), [false, false]);
    assert_eq!(
        mounted.content_calls.each_ref().map(|calls| calls.get()),
        [0, 0]
    );
    mounted.app.quit();
    Ok(())
}

#[test]
fn held_activation_does_not_follow_focus_to_another_header() -> TestResult {
    for activation in ["enter", "space"] {
        let mut mounted = Mounted::new(false);
        mounted.click("collapse-before")?;
        mounted.press("tab")?;
        let first_focus = mounted.window.update(|window, cx| window.focused(cx));
        mounted.key(activation, true, false)?;
        mounted.press("tab")?;
        assert_ne!(
            mounted.window.update(|window, cx| window.focused(cx)),
            first_focus
        );
        mounted.key(activation, true, true)?;
        mounted.key(activation, false, false)?;
        assert_eq!(mounted.expanded(), [false, false]);
        assert_eq!(mounted.boundary_clicks.get(), 0);
        mounted.press(activation)?;
        assert_eq!(mounted.expanded(), [false, true]);
        mounted.app.quit();
    }
    Ok(())
}

#[test]
fn tab_enter_expands_first_header_in_multiple_mode() -> TestResult {
    tab_activation(false, "enter")
}

#[test]
fn tab_space_expands_first_header_in_multiple_mode() -> TestResult {
    tab_activation(false, "space")
}

#[test]
fn tab_enter_expands_first_header_in_accordion_mode() -> TestResult {
    tab_activation(true, "enter")
}

#[test]
fn tab_space_expands_first_header_in_accordion_mode() -> TestResult {
    tab_activation(true, "space")
}

#[test]
fn tab_traversal_crosses_collapse_boundaries_and_expanded_body_actions() -> TestResult {
    let mut mounted = Mounted::new(false);
    mounted.click("collapse-before")?;
    let before = mounted.focused().ok_or("Before control must hold focus")?;
    assert_eq!(mounted.expanded(), [false, false]);

    mounted.press("tab")?;
    let first_header = mounted.focused().ok_or("first header must hold focus")?;
    assert_ne!(first_header, before);
    mounted.press("tab")?;
    let second_header = mounted.focused().ok_or("second header must hold focus")?;
    assert_ne!(second_header, first_header);
    mounted.press("tab")?;
    let after = mounted
        .focused()
        .ok_or("After control must hold focus after leaving Collapse")?;
    assert_ne!(after, second_header);
    assert!(
        !mounted
            .window
            .update(|window, cx| mounted.collapse_scope.contains_focused(window, cx))
    );
    mounted.press("enter")?;
    assert_eq!(
        (mounted.boundary_clicks.get(), mounted.expanded()),
        (1, [false, false])
    );

    mounted.press("shift-tab")?;
    assert_eq!(mounted.focused(), Some(second_header.clone()));
    mounted.press("enter")?;
    assert_eq!(mounted.expanded(), [false, true]);
    assert_eq!(mounted.focused(), Some(second_header.clone()));

    mounted.press("tab")?;
    let second_body = mounted
        .focused()
        .ok_or("second body action must hold focus")?;
    assert_ne!(second_body, second_header);
    assert_ne!(second_body, after);
    mounted.press("space")?;
    assert_eq!(mounted.body_clicks.get(), 1);
    mounted.press("tab")?;
    assert_eq!(mounted.focused(), Some(after.clone()));
    mounted.press("enter")?;
    assert_eq!(
        (mounted.boundary_clicks.get(), mounted.expanded()),
        (2, [false, true])
    );

    mounted.press("shift-tab")?;
    assert_eq!(mounted.focused(), Some(second_body.clone()));
    mounted.press("shift-tab")?;
    assert_eq!(mounted.focused(), Some(second_header.clone()));
    mounted.press("shift-tab")?;
    assert_eq!(mounted.focused(), Some(first_header.clone()));
    mounted.press("enter")?;
    assert_eq!(mounted.expanded(), [true, true]);
    mounted.press("shift-tab")?;
    assert_eq!(mounted.focused(), Some(before.clone()));

    mounted.press("tab")?;
    assert_eq!(mounted.focused(), Some(first_header.clone()));
    mounted.press("tab")?;
    let first_body = mounted
        .focused()
        .ok_or("first body action must hold focus")?;
    assert_ne!(first_body, first_header);
    assert_ne!(first_body, second_body);
    mounted.press("enter")?;
    assert_eq!(mounted.body_clicks.get(), 2);
    mounted.press("tab")?;
    assert_eq!(mounted.focused(), Some(second_header));
    mounted.press("shift-tab")?;
    assert_eq!(mounted.focused(), Some(first_body));
    assert_eq!(
        (mounted.boundary_clicks.get(), mounted.body_clicks.get()),
        (2, 2)
    );
    mounted.app.quit();
    Ok(())
}

fn body_alpha(mounted: &mut Mounted) -> Result<f32, Box<dyn std::error::Error>> {
    let (scale, quads) = mounted
        .window
        .update(|window, _| (window.scale_factor(), window.painted_quads()));
    let body = mounted
        .window
        .debug_bounds("first-body")
        .ok_or("expanded Collapse body missing")?
        .scale(scale);
    let center = body.center();
    let card = mounted
        .app
        .read(|cx| cx.global::<liora_core::Config>().theme.neutral.card);
    let mut alphas = quads.iter().filter_map(|quad| {
        let color = quad.background.as_solid()?;
        (quad.bounds.contains(&center)
            && (color.h - card.h).abs() < 0.001
            && (color.s - card.s).abs() < 0.001
            && (color.l - card.l).abs() < 0.001)
            .then_some(color.a)
    });
    let alpha = alphas.next().ok_or("expanded body background missing")?;
    assert!(
        alphas.next().is_none(),
        "multiple expanded body backgrounds"
    );
    Ok(alpha)
}

#[test]
fn expanded_body_animation_respects_reduced_motion_policy() -> TestResult {
    fn open_first(mounted: &mut Mounted) -> TestResult {
        let region = mounted
            .window
            .debug_bounds("collapse-region")
            .ok_or("Collapse region missing")?;
        let header = gpui::point(region.center().x, region.top() + region.size.height / 4.0);
        mounted.window.simulate_click(header, Modifiers::none());
        mounted.draw();
        Ok(())
    }

    let mut normal = Mounted::new(false);
    open_first(&mut normal)?;
    let initial = body_alpha(&mut normal)?;
    assert!(
        initial < 1.0,
        "normal motion should start below final opacity, got {initial}"
    );
    normal.app.advance_clock(Duration::from_millis(80));
    normal.draw();
    let intermediate = body_alpha(&mut normal)?;
    assert!(
        intermediate > initial && intermediate < 1.0,
        "normal motion should progress from {initial} to {intermediate}"
    );
    normal.app.advance_clock(Duration::from_millis(240));
    normal.draw();
    assert_eq!(body_alpha(&mut normal)?, 1.0);
    normal.app.quit();

    let mut reduced = Mounted::new(false);
    reduced.app.update(|cx| cx.set_reduce_motion(true));
    open_first(&mut reduced)?;
    assert_eq!(
        body_alpha(&mut reduced)?,
        1.0,
        "reduced motion must open at final opacity"
    );
    reduced.app.advance_clock(Duration::from_millis(80));
    reduced.draw();
    assert_eq!(body_alpha(&mut reduced)?, 1.0);
    reduced.app.quit();
    Ok(())
}

#[test]
fn collapse_transition_reversal_and_runtime_reduced_motion_reaches_final_state() -> TestResult {
    fn click_first_header(mounted: &mut Mounted) -> TestResult {
        let region = mounted
            .window
            .debug_bounds("collapse-region")
            .ok_or("Collapse region missing")?;
        let header = gpui::point(region.center().x, region.top() + px(10.0));
        mounted.window.simulate_click(header, Modifiers::none());
        mounted.draw();
        Ok(())
    }

    let mut mounted = Mounted::new(false);
    click_first_header(&mut mounted)?;
    assert_eq!(mounted.expanded(), [true, false]);
    mounted.app.advance_clock(Duration::from_millis(80));
    mounted.draw();
    assert!(body_alpha(&mut mounted)? < 1.0);

    click_first_header(&mut mounted)?;
    assert_eq!(mounted.expanded(), [false, false]);
    click_first_header(&mut mounted)?;
    assert_eq!(mounted.expanded(), [true, false]);
    assert!(body_alpha(&mut mounted)? < 1.0);
    mounted.app.advance_clock(Duration::from_millis(320));
    mounted.draw();
    assert_eq!(mounted.expanded(), [true, false]);
    assert_eq!(body_alpha(&mut mounted)?, 1.0);

    click_first_header(&mut mounted)?;
    click_first_header(&mut mounted)?;
    assert!(body_alpha(&mut mounted)? < 1.0);
    mounted.app.update(|cx| cx.set_reduce_motion(true));
    mounted.draw();
    assert_eq!(mounted.expanded(), [true, false]);
    assert_eq!(body_alpha(&mut mounted)?, 1.0);
    mounted.app.update(|cx| cx.set_reduce_motion(false));
    mounted.app.advance_clock(Duration::from_millis(320));
    mounted.draw();
    assert_eq!(body_alpha(&mut mounted)?, 1.0);
    mounted.app.quit();
    Ok(())
}

#[test]
fn closed_panel_retires_its_hitbox_and_stops_building_and_painting() -> TestResult {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let builds = Rc::new(Cell::new(0));
    let paints = Rc::new(Cell::new(0));
    let clicks = Rc::new(Cell::new(0));
    let handle = app.add_window({
        let builds = builds.clone();
        let paints = paints.clone();
        let clicks = clicks.clone();
        move |_, _| {
            Collapse::new().item("first", "First", move |_, _| {
                builds.set(builds.get() + 1);
                let paints = paints.clone();
                let clicks = clicks.clone();
                div()
                    .id("probe")
                    .size(px(48.))
                    .debug_selector(|| "panel-probe".into())
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                    .child(
                        gpui::canvas(|_, _, _| (), move |_, _, _, _| paints.set(paints.get() + 1))
                            .size_full(),
                    )
            })
        }
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    let draw = |window: &mut VisualTestContext| {
        window.update(|window, cx| {
            window.refresh();
            window.draw(cx);
        })
    };
    draw(&mut window);
    let header = gpui::point(px(24.), px(16.));
    window.simulate_click(header, Modifiers::none());
    draw(&mut window);
    let body = window
        .debug_bounds("panel-probe")
        .ok_or("missing expanded probe")?
        .center();
    window.simulate_click(body, Modifiers::none());
    assert_eq!(clicks.get(), 1);
    let open = (builds.get(), paints.get());
    assert!(open.0 > 0 && open.1 > 0);
    // Collapse during pop-in. Force unrelated redraws beyond the old animation deadline.
    window.simulate_click(header, Modifiers::none());
    draw(&mut window);
    assert!(window.debug_bounds("panel-probe").is_none());
    let closed = (builds.get(), paints.get());
    window.simulate_click(body, Modifiers::none());
    for _ in 0..32 {
        app.advance_clock(Duration::from_millis(16));
        draw(&mut window);
    }
    assert_eq!(clicks.get(), 1);
    assert_eq!((builds.get(), paints.get()), closed);
    window.simulate_click(header, Modifiers::none());
    draw(&mut window);
    assert!(builds.get() > closed.0 && paints.get() > closed.1);
    window.simulate_click(body, Modifiers::none());
    assert_eq!(clicks.get(), 2);
    app.quit();
    Ok(())
}

#[test]
fn unmounting_collapse_releases_transition_owner() -> TestResult {
    let mut mounted = Mounted::new(false);
    let region = mounted
        .window
        .debug_bounds("collapse-region")
        .ok_or("Collapse region missing")?;
    let header = gpui::point(region.center().x, region.top() + px(10.0));
    mounted.window.simulate_click(header, Modifiers::none());
    mounted.draw();
    mounted.app.advance_clock(Duration::from_millis(80));

    mounted.handle.update(&mut mounted.app, |surface, _, cx| {
        surface.collapse = None;
        cx.notify();
    })?;
    mounted.draw();
    assert!(
        mounted.window.debug_bounds("first-body").is_none(),
        "unmounted Collapse body must not remain in the rendered tree"
    );
    assert!(
        mounted.collapse_lifetime.upgrade().is_none(),
        "unmount must release the Collapse transition owner"
    );

    mounted.app.advance_clock(Duration::from_millis(320));
    assert!(
        mounted.collapse_lifetime.upgrade().is_none(),
        "advancing after unmount must not revive the Collapse owner"
    );
    mounted.app.quit();
    Ok(())
}
