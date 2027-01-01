use super::Slider;
use gpui::{
    AppContext, Bounds, Context, Entity, FocusHandle, Focusable, IntoElement, Pixels, Render,
    TestAppContext, VisualTestContext, Window, div, prelude::*, px,
};
use liora_core::Config;
use std::{cell::RefCell, rc::Rc};

type Changes = Rc<RefCell<Vec<f64>>>;

struct Surface {
    sliders: Vec<Entity<Slider>>,
    before: FocusHandle,
    after: FocusHandle,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("slider-test-surface")
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .on_key_down(|event, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if event.keystroke.key == "tab"
                    && !modifiers.control
                    && !modifiers.alt
                    && !modifiers.platform
                    && !modifiers.function
                {
                    if modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    cx.stop_propagation();
                }
            })
            .child(
                div()
                    .id("slider-before")
                    .h(px(24.))
                    .track_focus(&self.before)
                    .tab_index(0),
            )
            .children(self.sliders.iter().cloned())
            .child(
                div()
                    .id("slider-after")
                    .h(px(24.))
                    .track_focus(&self.after)
                    .tab_index(0),
            )
    }
}

fn mount(
    app: &mut TestAppContext,
    sliders: Vec<Entity<Slider>>,
) -> (VisualTestContext, FocusHandle) {
    let (before, after) = app.update(|cx| {
        (
            cx.focus_handle().tab_stop(true).tab_index(0),
            cx.focus_handle().tab_stop(true).tab_index(0),
        )
    });
    let initial = before.clone();
    let final_focus = after.clone();
    let handle = app.add_window(move |_, _| Surface {
        sliders,
        before,
        after,
    });
    let mut window = VisualTestContext::from_window(handle.into(), app);
    window.update(|window, cx| {
        window.draw(cx);
        window.focus(&initial, cx);
    });
    (window, final_focus)
}

fn slider(app: &mut TestAppContext, disabled: bool, changes: Changes) -> Entity<Slider> {
    app.new(|cx| {
        Slider::new(7., cx)
            .min(3.)
            .max(10.)
            .step(4.)
            .aria_label("Playback volume")
            .disabled(disabled)
            .on_change(move |value, _, _| changes.borrow_mut().push(value))
    })
}

fn press(window: &mut VisualTestContext, key: &str) {
    window.simulate_keystrokes(key);
    window.update(|window, cx| window.draw(cx));
}

fn outline_quads(window: &mut VisualTestContext, bounds: Bounds<Pixels>) -> usize {
    window.update(|window, cx| {
        let primary = cx.global::<Config>().theme.primary.base;
        // Rounded track fills can also have thin masks. Only the hollow border is focus.
        let expected = bounds.dilate(px(2.0)).scale(window.scale_factor());
        window
            .painted_quads()
            .iter()
            .filter(|quad| {
                quad.border_color == primary
                    && quad.border_widths.top.0 == 2.0 * window.scale_factor()
                    && quad.background == gpui::transparent_black().into()
                    && quad.bounds == expected
            })
            .count()
    })
}

#[test]
fn public_arrow_and_endpoint_keys_commit_once_and_preserve_modified_keys() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let slider = slider(&mut app, false, changes.clone());
    let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
    let (mut window, _) = mount(&mut app, vec![slider]);
    window.update(|window, cx| window.focus(&focus, cx));
    for key in ["right", "right", "ctrl-left", "home", "left", "end", "down"] {
        press(&mut window, key);
    }
    assert_eq!(*changes.borrow(), [10., 3., 10., 7.]);
    app.quit();
}

#[test]
fn off_grid_endpoints_step_to_the_adjacent_value_in_both_directions() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    for (min, max, step, adjacent) in [
        (0.0_f64, 9., 4., 8.),
        (9., 0., 4., 8.),
        (0., 10., 4., 8.),
        (3., 10., 4., 7.),
        (0., 3., 4., 0.),
    ] {
        let changes = Changes::default();
        let recorded = changes.clone();
        let slider = app.new(|cx| {
            Slider::new(min.min(max), cx)
                .min(min)
                .max(max)
                .step(step)
                .on_change(move |value, _, _| recorded.borrow_mut().push(value))
        });
        let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
        let (mut window, _) = mount(&mut app, vec![slider]);
        window.update(|window, cx| window.focus(&focus, cx));
        for key in ["end", "left", "right", "down", "up", "end"] {
            press(&mut window, key);
        }
        assert_eq!(
            *changes.borrow(),
            [min.max(max), adjacent, min.max(max), adjacent, min.max(max)],
            "range {min}..{max}, step {step}"
        );
    }
    app.quit();
}

#[test]
fn decimal_grid_endpoint_decrements_a_full_step_without_near_duplicate_callbacks() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let recorded = changes.clone();
    let slider = app.new(|cx| {
        Slider::new(0., cx)
            .max(0.9)
            .step(0.3)
            .on_change(move |value, _, _| recorded.borrow_mut().push(value))
    });
    let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
    let (mut window, _) = mount(&mut app, vec![slider]);
    window.update(|window, cx| window.focus(&focus, cx));
    for key in [
        "end", "left", "left", "left", "right", "right", "right", "right",
    ] {
        press(&mut window, key);
    }
    let actual = changes.borrow();
    assert_eq!(actual.len(), 7, "callbacks {actual:?}");
    for (actual, expected) in actual.iter().zip([0.9, 0.6, 0.3, 0., 0.3, 0.6, 0.9]) {
        assert!(
            (actual - expected).abs() <= f64::EPSILON,
            "callbacks {actual:?}"
        );
    }
    app.quit();
}

#[test]
fn subnormal_keyboard_grid_keeps_distinct_representable_steps() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let recorded = changes.clone();
    let unit = f64::from_bits(1);
    let slider = app.new(|cx| {
        Slider::new(0., cx)
            .max(unit * 3.)
            .step(unit)
            .on_change(move |value, _, _| recorded.borrow_mut().push(value))
    });
    let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
    let (mut window, _) = mount(&mut app, vec![slider]);
    window.update(|window, cx| window.focus(&focus, cx));
    for key in ["right", "right", "right", "right", "left", "left", "left"] {
        press(&mut window, key);
    }
    assert_eq!(
        *changes.borrow(),
        [unit, unit * 2., unit * 3., unit * 2., unit, 0.]
    );
    app.quit();
}

#[test]
fn rendered_slider_clamps_out_of_range_value_before_keyboard_change() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let recorded = changes.clone();
    let slider = app.new(|cx| {
        Slider::new(999.0, cx)
            .min(10.0)
            .max(3.0)
            .step(4.0)
            .on_change(move |value, _, _| recorded.borrow_mut().push(value))
    });
    let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
    let (mut window, _) = mount(&mut app, vec![slider.clone()]);
    assert_eq!(app.update(|cx| slider.read(cx).value), 10.0);
    window.update(|window, cx| window.focus(&focus, cx));
    press(&mut window, "home");
    assert_eq!(app.update(|cx| slider.read(cx).value), 3.0);
    assert_eq!(*changes.borrow(), [3.0]);
    app.quit();
}

#[test]
fn rendered_slider_exports_numeric_range_and_step() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    for disabled in [false, true] {
        let slider = slider(&mut app, disabled, Changes::default());
        let (mut window, _) = mount(&mut app, vec![slider.clone()]);
        window.update(|window, cx| {
            slider.update(cx, |slider, cx| {
                let element = slider.render(window, cx).into_element();
                assert_eq!(element.a11y_role(), Some(gpui::Role::Slider));
                let mut node = gpui::accesskit::Node::new(gpui::Role::Slider);
                element.write_a11y_info(&mut node);
                assert_eq!(node.label(), Some("Playback volume"));
                assert_eq!(node.numeric_value(), Some(7.));
                assert_eq!(node.min_numeric_value(), Some(3.));
                assert_eq!(node.max_numeric_value(), Some(10.));
                assert_eq!(node.numeric_value_step(), Some(4.));
            });
        });
    }
    app.quit();
}

#[test]
fn keyboard_change_updates_rendered_slider_value_metadata() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let slider = slider(&mut app, false, changes.clone());
    let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
    let (mut window, _) = mount(&mut app, vec![slider.clone()]);
    window.update(|window, cx| window.focus(&focus, cx));

    press(&mut window, "right");
    assert_eq!(*changes.borrow(), [10.]);
    window.update(|window, cx| {
        slider.update(cx, |slider, cx| {
            let element = slider.render(window, cx).into_element();
            let mut node = gpui::accesskit::Node::new(gpui::Role::Slider);
            element.write_a11y_info(&mut node);
            assert_eq!(element.a11y_role(), Some(gpui::Role::Slider));
            assert_eq!(node.label(), Some("Playback volume"));
            assert_eq!(node.numeric_value(), Some(10.));
            assert_eq!(node.numeric_value_step(), Some(4.));
            assert_eq!(node.min_numeric_value(), Some(3.));
            assert_eq!(node.max_numeric_value(), Some(10.));
        });
    });
    app.quit();
}

#[test]
fn keyboard_value_change_retains_slider_focus_and_tab_order() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let slider = slider(&mut app, false, changes.clone());
    let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
    let (mut window, after) = mount(&mut app, vec![slider]);

    press(&mut window, "tab");
    window.update(|window, _| assert!(focus.is_focused(window)));
    press(&mut window, "right");
    assert_eq!(*changes.borrow(), [10.]);
    window.update(|window, _| assert!(focus.is_focused(window)));
    press(&mut window, "tab");
    window.update(|window, _| assert!(after.is_focused(window)));
    assert_eq!(*changes.borrow(), [10.]);
    app.quit();
}

#[test]
fn immediate_drag_paints_latest_value_across_motion_policy_reversal_and_removal()
-> Result<(), Box<dyn std::error::Error>> {
    for reduced in [false, true] {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        app.update(|cx| cx.set_reduce_motion(reduced));
        let changes = Changes::default();
        let recorded = changes.clone();
        let slider = app.new(|cx| {
            Slider::new(50., cx).on_change(move |value, _, _| recorded.borrow_mut().push(value))
        });
        let (mut window, _) = mount(&mut app, vec![slider.clone()]);
        let bounds = app
            .update(|cx| slider.read(cx).last_bounds)
            .ok_or("Slider bounds missing")?;
        // Track coordinates include the thumb radius reserved at each end of the hitbox.
        let (track_left, track_width) = Slider::track_span(bounds);
        let position =
            |fraction: f32| gpui::point(track_left + track_width * fraction, bounds.center().y);
        let assert_painted = |window: &mut VisualTestContext,
                              value: f64|
         -> Result<(), Box<dyn std::error::Error>> {
            window.update(|window, cx| {
                window.draw(cx);
                slider.update(cx, |slider, cx| {
                    let element = slider.render(window, cx).into_element();
                    let mut node = gpui::accesskit::Node::new(gpui::Role::Slider);
                    element.write_a11y_info(&mut node);
                    assert_eq!(node.numeric_value(), Some(value));
                });
                let scale = window.scale_factor();
                let primary = cx.global::<Config>().theme.primary.base.into();
                let quads = window.painted_quads();
                let active = quads
                    .iter()
                    .find(|quad| {
                        quad.background == primary && quad.bounds.size.height == px(6.).scale(scale)
                    })
                    .ok_or("painted active track missing")?;
                let thumb = quads
                    .iter()
                    .find(|quad| {
                        quad.background == primary
                            && quad.bounds.size == gpui::size(px(16.), px(16.)).scale(scale)
                    })
                    .ok_or("painted thumb missing")?;
                assert_eq!(active.bounds.left(), track_left.scale(scale));
                assert!(
                    (active.bounds.size.width.0
                        - track_width.scale(scale).0 * (value as f32 / 100.))
                        .abs()
                        < 0.01
                );
                assert!(
                    (thumb.bounds.center().x.0 - position(value as f32 / 100.).scale(scale).x.0)
                        .abs()
                        < 0.01
                );
                assert_eq!(thumb.bounds.center().y, bounds.center().y.scale(scale));
                Ok(())
            })
        };
        assert_painted(&mut window, 50.)?;
        window.simulate_mouse_down(
            position(0.25),
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        assert_eq!(*changes.borrow(), [25.]);
        assert_painted(&mut window, 25.)?;
        window.simulate_mouse_move(
            position(0.75),
            Some(gpui::MouseButton::Left),
            gpui::Modifiers::none(),
        );
        assert_eq!(*changes.borrow(), [25., 75.]);
        assert_painted(&mut window, 75.)?;

        app.update(|cx| cx.set_reduce_motion(!reduced));
        window.simulate_mouse_move(
            position(0.25),
            Some(gpui::MouseButton::Left),
            gpui::Modifiers::none(),
        );
        assert_eq!(*changes.borrow(), [25., 75., 25.]);
        assert_painted(&mut window, 25.)?;
        // Inspect next-frame callbacks without drawing: immediate Sliders own no animation loop.
        window.update(|window, cx| assert_eq!(window.run_next_frame_callbacks(cx), 0));
        window.simulate_mouse_up(
            position(0.5),
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        assert_eq!(*changes.borrow(), [25., 75., 25., 50.]);
        assert_painted(&mut window, 50.)?;
        window.update(|window, cx| assert_eq!(window.run_next_frame_callbacks(cx), 0));
        window.simulate_mouse_down(
            position(0.25),
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        assert_eq!(*changes.borrow(), [25., 75., 25., 50., 25.]);
        assert_painted(&mut window, 25.)?;

        window.update(|window, cx| {
            let surface = window.root::<Surface>().flatten().expect("Slider surface");
            surface.update(cx, |surface, cx| {
                surface.sliders.clear();
                cx.notify();
            });
            window.draw(cx);
        });
        window.simulate_mouse_down(
            position(0.75),
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        window.simulate_mouse_move(
            position(0.25),
            Some(gpui::MouseButton::Left),
            gpui::Modifiers::none(),
        );
        window.simulate_mouse_up(
            position(0.25),
            gpui::MouseButton::Left,
            gpui::Modifiers::none(),
        );
        window.advance_clock(std::time::Duration::from_secs(1));
        window.run_until_parked();
        window.update(|window, cx| assert_eq!(window.run_next_frame_callbacks(cx), 0));
        assert_eq!(*changes.borrow(), [25., 75., 25., 50., 25.]);
        app.quit();
    }
    Ok(())
}

#[test]
fn pointer_updates_share_the_min_origin_grid_and_stop_after_release() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let slider = slider(&mut app, false, changes.clone());
    let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
    let (mut window, _) = mount(&mut app, vec![slider.clone()]);
    let bounds = app.update(|cx| slider.read(cx).last_bounds);
    assert!(bounds.is_some());
    if let Some(bounds) = bounds {
        let left = gpui::point(bounds.left(), bounds.center().y);
        let right = gpui::point(bounds.right(), bounds.center().y);
        window.simulate_mouse_down(left, gpui::MouseButton::Left, gpui::Modifiers::none());
        window.update(|window, _| assert!(focus.is_focused(window)));
        window.simulate_mouse_move(
            right,
            Some(gpui::MouseButton::Left),
            gpui::Modifiers::none(),
        );
        window.simulate_mouse_up(right, gpui::MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_move(left, None, gpui::Modifiers::none());
    }
    assert_eq!(*changes.borrow(), [3., 10.]);
    app.quit();
}

#[test]
fn drag_capture_updates_only_its_owner_and_retains_the_endpoint_after_release() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let other_changes = Changes::default();
    let first = slider(&mut app, false, changes.clone());
    let other = slider(&mut app, false, other_changes.clone());
    let (mut window, _) = mount(&mut app, vec![first.clone(), other.clone()]);
    let first_bounds = app.update(|cx| first.read(cx).last_bounds);
    let other_bounds = app.update(|cx| other.read(cx).last_bounds);
    assert!(first_bounds.is_some() && other_bounds.is_some());
    if let (Some(first_bounds), Some(other_bounds)) = (first_bounds, other_bounds) {
        let start = gpui::point(first_bounds.left(), first_bounds.center().y);
        let outside = gpui::point(first_bounds.right() + px(50.), other_bounds.center().y);
        window.simulate_mouse_down(start, gpui::MouseButton::Left, gpui::Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        window.simulate_mouse_move(
            outside,
            Some(gpui::MouseButton::Left),
            gpui::Modifiers::none(),
        );
        assert_eq!(
            *changes.borrow(),
            [3., 10.],
            "drag must update before release"
        );
        assert!(other_changes.borrow().is_empty());
        window.simulate_mouse_up(outside, gpui::MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_move(start, None, gpui::Modifiers::none());
    }
    assert_eq!(*changes.borrow(), [3., 10.]);
    assert!(other_changes.borrow().is_empty());
    app.quit();
}

#[test]
fn fresh_press_on_another_slider_replaces_a_drag_with_a_missing_release()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let first_changes = Changes::default();
    let second_changes = Changes::default();
    let first = slider(&mut app, false, first_changes.clone());
    let second = slider(&mut app, false, second_changes.clone());
    let (mut window, _) = mount(&mut app, vec![first.clone(), second.clone()]);
    let first_bounds = app
        .update(|cx| first.read(cx).last_bounds)
        .ok_or("first Slider bounds missing")?;
    let second_bounds = app
        .update(|cx| second.read(cx).last_bounds)
        .ok_or("second Slider bounds missing")?;
    let first_left = gpui::point(first_bounds.left() + px(1.), first_bounds.center().y);
    let second_left = gpui::point(second_bounds.left() + px(1.), second_bounds.center().y);
    let second_right = gpui::point(second_bounds.right() - px(1.), second_bounds.center().y);
    let modifiers = gpui::Modifiers::none();
    let left = gpui::MouseButton::Left;
    window.simulate_mouse_down(first_left, left, modifiers);
    // No release or intervening move reached the window before the next press.
    window.simulate_mouse_down(second_left, left, modifiers);
    window.simulate_mouse_move(second_right, Some(left), modifiers);
    assert_eq!(*second_changes.borrow(), [3., 10.]);
    assert_eq!(*first_changes.borrow(), [3.]);
    window.simulate_mouse_up(second_bounds.center(), left, modifiers);
    window.simulate_mouse_move(second_left, Some(left), modifiers);
    assert_eq!(*second_changes.borrow(), [3., 10., 7.]);
    assert_eq!(*first_changes.borrow(), [3.]);
    app.quit();
    Ok(())
}

#[test]
fn lost_left_release_cancels_drag_until_a_fresh_left_press()
-> Result<(), Box<dyn std::error::Error>> {
    for button in [None, Some(gpui::MouseButton::Right)] {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Changes::default();
        let slider = slider(&mut app, false, changes.clone());
        let (mut window, _) = mount(&mut app, vec![slider.clone()]);
        let bounds = app
            .update(|cx| slider.read(cx).last_bounds)
            .ok_or("rendered Slider bounds missing")?;
        let left = gpui::point(bounds.left() + px(1.), bounds.center().y);
        let right = gpui::point(bounds.right() - px(1.), bounds.center().y);
        let modifiers = gpui::Modifiers::none();
        window.simulate_mouse_down(left, gpui::MouseButton::Left, modifiers);
        assert_eq!(*changes.borrow(), [3.]);
        window.simulate_mouse_move(right, button, modifiers);
        assert_eq!(
            *changes.borrow(),
            [3.],
            "non-left move changed value: {button:?}"
        );
        window.simulate_mouse_move(right, Some(gpui::MouseButton::Left), modifiers);
        window.simulate_mouse_up(right, gpui::MouseButton::Left, modifiers);
        assert_eq!(*changes.borrow(), [3.], "cancelled drag was resurrected");
        window.simulate_mouse_down(right, gpui::MouseButton::Left, modifiers);
        window.simulate_mouse_move(left, Some(gpui::MouseButton::Left), modifiers);
        window.simulate_mouse_up(right, gpui::MouseButton::Left, modifiers);
        window.simulate_mouse_move(left, None, modifiers);
        assert_eq!(*changes.borrow(), [3., 10., 3., 10.]);
        app.quit();
    }
    Ok(())
}

#[test]
fn disabled_pointer_preserves_predecessor_focus_and_tab_skips_to_successor() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let slider = slider(&mut app, true, changes.clone());
    let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
    let (mut window, after) = mount(&mut app, vec![slider.clone()]);
    let predecessor = window.update(|window, cx| window.focused(cx));
    assert!(predecessor.is_some());
    let bounds = app.update(|cx| slider.read(cx).last_bounds);
    assert!(bounds.is_some());
    if let (Some(predecessor), Some(bounds)) = (predecessor, bounds) {
        let right = gpui::point(bounds.right() - px(1.), bounds.center().y);
        let left = gpui::point(bounds.left() + px(1.), bounds.center().y);
        assert!(left.x < right.x);
        let button = gpui::MouseButton::Left;
        let modifiers = gpui::Modifiers::none();
        let assert_unchanged = |window: &mut VisualTestContext, phase: &str| {
            window.update(|window, cx| {
                assert!(predecessor.is_focused(window), "{phase}");
                assert!(!focus.is_focused(window), "{phase}");
                assert_eq!(slider.read(cx).value, 7., "{phase}");
            });
            assert!(changes.borrow().is_empty(), "{phase}");
        };

        window.simulate_mouse_down(right, button, modifiers);
        assert_unchanged(&mut window, "press");
        window.simulate_mouse_move(left, Some(button), modifiers);
        assert_unchanged(&mut window, "drag");
        window.simulate_mouse_up(left, button, modifiers);
        assert_unchanged(&mut window, "release");
        window.simulate_mouse_move(right, None, modifiers);
        assert_unchanged(&mut window, "move after release");

        press(&mut window, "tab");
        window.update(|window, _| {
            assert!(after.is_focused(window));
            assert!(!focus.is_focused(window));
        });
        press(&mut window, "shift-tab");
        window.update(|window, _| assert!(predecessor.is_focused(window)));
    }
    app.quit();
}

#[test]
fn slider_focus_ring_tracks_keyboard_focus_and_never_paints_when_disabled()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let enabled = slider(&mut app, false, changes.clone());
    let focus = app.update(|cx| enabled.read(cx).focus_handle(cx));
    let (mut window, after) = mount(&mut app, vec![enabled.clone()]);
    let before = window
        .update(|window, cx| window.focused(cx))
        .ok_or("initial focus missing")?;
    let bounds = app
        .update(|cx| enabled.read(cx).last_bounds)
        .ok_or("rendered Slider bounds missing")?;

    assert_eq!(outline_quads(&mut window, bounds), 0, "unfocused Slider");
    press(&mut window, "tab");
    window.update(|window, _| assert!(focus.is_focused(window)));
    assert!(
        outline_quads(&mut window, bounds) > 0,
        "keyboard focus ring missing"
    );

    press(&mut window, "right");
    assert_eq!(*changes.borrow(), [10.]);
    assert!(
        outline_quads(&mut window, bounds) > 0,
        "value change cleared the focus ring"
    );

    press(&mut window, "shift-tab");
    window.update(|window, _| {
        assert!(before.is_focused(window));
        assert!(!focus.is_focused(window));
    });
    assert_eq!(
        outline_quads(&mut window, bounds),
        0,
        "focus ring leaked after reverse Tab"
    );

    press(&mut window, "tab");
    press(&mut window, "tab");
    window.update(|window, _| {
        assert!(after.is_focused(window));
        assert!(!focus.is_focused(window));
    });
    assert_eq!(
        outline_quads(&mut window, bounds),
        0,
        "focus ring leaked after Tab"
    );

    press(&mut window, "shift-tab");
    window.update(|window, _| assert!(focus.is_focused(window)));
    assert!(
        outline_quads(&mut window, bounds) > 0,
        "keyboard refocus ring missing"
    );
    window.simulate_mouse_down(
        bounds.center(),
        gpui::MouseButton::Left,
        gpui::Modifiers::none(),
    );
    window.simulate_mouse_up(
        bounds.center(),
        gpui::MouseButton::Left,
        gpui::Modifiers::none(),
    );
    window.update(|window, cx| window.draw(cx));
    window.update(|window, _| assert!(focus.is_focused(window)));
    assert_eq!(
        outline_quads(&mut window, bounds),
        0,
        "pointer focus painted a keyboard focus ring"
    );
    press(&mut window, "right");
    assert!(
        outline_quads(&mut window, bounds) > 0,
        "keyboard input did not restore the focus ring"
    );
    app.quit();

    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let disabled_changes = Changes::default();
    let disabled = slider(&mut app, true, disabled_changes.clone());
    let disabled_focus = app.update(|cx| disabled.read(cx).focus_handle(cx));
    let (mut window, _) = mount(&mut app, vec![disabled.clone()]);
    let bounds = app
        .update(|cx| disabled.read(cx).last_bounds)
        .ok_or("disabled Slider bounds missing")?;
    window.update(|window, cx| window.focus(&disabled_focus, cx));
    press(&mut window, "right");
    window.update(|window, _| assert!(disabled_focus.is_focused(window)));
    assert!(disabled_changes.borrow().is_empty());
    assert_eq!(
        outline_quads(&mut window, bounds),
        0,
        "disabled Slider painted a keyboard focus ring"
    );
    app.quit();
    Ok(())
}

#[test]
fn disabled_slider_rejects_keyboard_and_pointer_changes() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let slider = slider(&mut app, true, changes.clone());
    let focus = app.update(|cx| slider.read(cx).focus_handle(cx));
    let (mut window, _) = mount(&mut app, vec![slider.clone()]);
    window.update(|window, cx| window.focus(&focus, cx));
    for key in ["right", "left", "home", "end"] {
        press(&mut window, key);
    }
    let bounds = app.update(|cx| slider.read(cx).last_bounds);
    assert!(bounds.is_some());
    if let Some(bounds) = bounds {
        let point = bounds.center();
        window.simulate_mouse_down(point, gpui::MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_up(point, gpui::MouseButton::Left, gpui::Modifiers::none());
    }
    assert!(changes.borrow().is_empty());
    app.quit();
}

#[test]
fn public_tab_traversal_reaches_enabled_slider_and_skips_disabled_slider() {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let enabled = slider(&mut app, false, changes.clone());
    let disabled = slider(&mut app, true, changes);
    let focus = app.update(|cx| enabled.read(cx).focus_handle(cx));
    let (mut window, after) = mount(&mut app, vec![enabled, disabled]);
    press(&mut window, "tab");
    window.update(|window, _| {
        assert!(
            focus.is_focused(window),
            "enabled Slider must be keyboard reachable"
        )
    });
    press(&mut window, "tab");
    window.update(|window, _| {
        assert!(
            after.is_focused(window),
            "disabled Slider must not enter tab order"
        )
    });
    press(&mut window, "shift-tab");
    window.update(|window, _| assert!(focus.is_focused(window)));
    app.quit();
}

#[test]
fn change_callback_can_read_and_update_its_slider_during_dispatch()
-> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let recorded = changes.clone();
    let slider = app.new(|cx| {
        let owner = cx.weak_entity();
        Slider::new(7., cx)
            .min(3.)
            .max(10.)
            .step(4.)
            .on_change(move |value, _, cx| {
                // A controlled host can synchronously inspect and update the original entity.
                if let Some(owner) = owner.upgrade() {
                    assert_eq!(owner.read(cx).value(), value);
                    owner.update(cx, |slider, _| {
                        slider.aria_label = Some(format!("Value {value}").into());
                    });
                    recorded.borrow_mut().push(value);
                }
            })
    });
    let (mut window, _) = mount(&mut app, vec![slider.clone()]);
    let bounds = app
        .update(|cx| slider.read(cx).last_bounds)
        .ok_or("rendered Slider bounds missing")?;
    press(&mut window, "tab");
    press(&mut window, "right");
    assert_eq!(*changes.borrow(), [10.]);
    let left = gpui::point(bounds.left() + px(1.), bounds.center().y);
    let beyond = gpui::point(bounds.right() + px(50.), bounds.center().y);
    let button = gpui::MouseButton::Left;
    let modifiers = gpui::Modifiers::none();
    window.simulate_mouse_down(left, button, modifiers);
    for _ in 0..20 {
        window.simulate_mouse_move(beyond, Some(button), modifiers);
    }
    assert_eq!(*changes.borrow(), [10., 3., 10.]);
    window.simulate_mouse_up(bounds.center(), button, modifiers);
    window.simulate_mouse_move(beyond, Some(button), modifiers);
    assert_eq!(*changes.borrow(), [10., 3., 10., 7.]);
    app.update(|cx| {
        let slider = slider.read(cx);
        assert!(!slider.is_dragging);
        assert_eq!(
            slider
                .aria_label
                .as_ref()
                .map(|text| text.resolve(cx))
                .as_deref(),
            Some("Value 7")
        );
    });
    app.quit();
    Ok(())
}

#[test]
fn hit_area_covers_the_entire_thumb_at_both_endpoints() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = TestAppContext::single();
    app.update(crate::init_liora);
    let changes = Changes::default();
    let slider = slider(&mut app, false, changes.clone());
    let (mut window, _) = mount(&mut app, vec![slider.clone()]);
    let bounds = app
        .update(|cx| slider.read(cx).last_bounds)
        .ok_or("missing bounds")?;
    // Press in the extra padding, outside the visible thumb's original 16 px height.
    for x in [bounds.left() + px(1.), bounds.right() - px(1.)] {
        let pos = gpui::point(x, bounds.center().y - px(11.));
        window.simulate_mouse_down(pos, gpui::MouseButton::Left, gpui::Modifiers::none());
        window.simulate_mouse_up(pos, gpui::MouseButton::Left, gpui::Modifiers::none());
        window.update(|window, cx| {
            window.draw(cx);
            let scaled = bounds.scale(window.scale_factor());
            let thumb = window.painted_quads().into_iter().find(|quad| {
                quad.bounds.size == gpui::size(px(16.), px(16.)).scale(window.scale_factor())
            });
            assert!(thumb.is_some_and(|thumb| {
                thumb.bounds.left() >= scaled.left() && thumb.bounds.right() <= scaled.right()
            }));
        });
    }
    assert_eq!(*changes.borrow(), [3., 10.]);
    app.quit();
    Ok(())
}

#[test]
fn narrow_tracks_never_generate_negative_travel() {
    // Even when no horizontal travel remains, a compact thumb stays in the hitbox.
    for width in [0., 10., 16., 16.5, 24., 100.] {
        let bounds = Bounds::new(gpui::point(px(10.), px(5.)), gpui::size(px(width), px(24.)));
        let (left, travel) = Slider::track_span(bounds);
        assert!(travel >= px(0.));
        assert_eq!(left + travel / 2., bounds.center().x);
        assert_eq!(travel, px((width - 16.).max(0.)));
    }
}
