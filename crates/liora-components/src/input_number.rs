//! Input Number module
//!
//! This public module implements the Liora numeric input component with increment/decrement controls. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate

use crate::Input;
use gpui::{App, Context, Entity, FocusHandle, Focusable, Render, Window, prelude::*, px};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control input number controls position behavior
pub enum InputNumberControlsPosition {
    /// Lays out content in the horizontal direction
    Horizontal,
    /// Places the overlay to the right of the anchor
    Right,
}

/// Fluent native GPUI component for rendering Liora input number
pub struct InputNumber {
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
    disabled: bool,
    controls_position: InputNumberControlsPosition,
    input: Entity<Input>,
    initialized: bool,
    // Keep the blur subscription tied to this entity so unmounting releases it cleanly.
    _blur_subscription: Option<gpui::Subscription>,
    on_change: Option<Rc<dyn Fn(f64, &mut Window, &mut App) + 'static>>,
}

impl InputNumber {
    /// Creates `InputNumber` initialized from the supplied value
    pub fn new(value: f64, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            Input::new(format!("{:.*}", 0, value), cx).filter(|text| {
                if text.is_empty() {
                    return true;
                }
                let Some(first) = text.chars().next() else {
                    return true;
                };
                if first == '+' || first == '-' {
                    let rest: String = text.chars().skip(1).collect();
                    if rest.is_empty() {
                        return true;
                    }
                    rest.chars().all(|c| c.is_ascii_digit() || c == '.')
                        && rest.matches('.').count() <= 1
                } else {
                    text.chars().all(|c| c.is_ascii_digit() || c == '.')
                        && text.matches('.').count() <= 1
                }
            })
        });

        Self {
            value,
            min: f64::MIN,
            max: f64::MAX,
            step: 1.0,
            precision: 0,
            disabled: false,
            controls_position: InputNumberControlsPosition::Horizontal,
            input,
            initialized: false,
            _blur_subscription: None,
            on_change: None,
        }
    }

    /// Sets a finite lower boundary no greater than the current upper boundary
    /// Invalid values preserve the previous boundary; equal endpoints are valid
    pub fn min(mut self, min: f64) -> Self {
        if min.is_finite() && min <= self.max {
            self.min = min;
        }
        self
    }
    /// Sets a finite upper boundary no less than the current lower boundary
    /// Invalid values preserve the previous boundary; equal endpoints are valid
    pub fn max(mut self, max: f64) -> Self {
        if max.is_finite() && max >= self.min {
            self.max = max;
        }
        self
    }
    /// Sets the increment used by numeric or time controls
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }
    /// Sets the precision value used by the component
    pub fn precision(mut self, p: usize) -> Self {
        self.precision = p;
        self
    }
    /// Toggles the disabled state and suppresses user interaction when enabled
    pub fn disabled(mut self, d: bool, cx: &mut Context<Self>) -> Self {
        self.disabled = d;
        self.input.update(cx, |input, cx| {
            input.set_disabled(d, cx);
        });
        self
    }
    /// Sets the controls position value used by the component
    pub fn controls_position(mut self, pos: InputNumberControlsPosition) -> Self {
        self.controls_position = pos;
        self
    }

    /// Reports numeric changes after the field has released its entity borrow.
    /// The host can read or update the same number from the callback.
    pub fn on_change(mut self, cb: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }

    fn set_numeric_value(&mut self, val: f64, window: &mut Window, cx: &mut Context<Self>) {
        let scale = 10_f64.powi(self.precision.min(308) as i32);
        // Use decimal values inside the bounds; when none exist retain exact bounds and display
        let min = if (self.min * scale).round() / scale == self.min {
            self.min
        } else {
            (self.min * scale).ceil() / scale
        };
        let min = if min.is_finite() { min } else { self.min };
        let max = if (self.max * scale).round() / scale == self.max {
            self.max
        } else {
            (self.max * scale).floor() / scale
        };
        let max = if max.is_finite() { max } else { self.max };
        let val = if min.is_finite() && max.is_finite() && min <= max {
            let rounded = format!("{:.*}", self.precision, val.clamp(min, max))
                .parse::<f64>()
                .unwrap_or(self.value);
            rounded.clamp(min, max)
        } else {
            val.clamp(self.min, self.max)
        };
        if val != self.value {
            self.value = val;
            if let Some(callback) = self.on_change.clone() {
                // Render, blur and input listeners all hold this number while committing.
                // Dispatch after those borrows end, without retaining a detached field.
                let owner = cx.weak_entity();
                window.defer(cx, move |window, cx| {
                    if owner.upgrade().is_some() {
                        callback(val, window, cx);
                    }
                });
            }
            cx.notify();
        }
    }

    fn set_value(&mut self, val: f64, window: &mut Window, cx: &mut Context<Self>) {
        self.set_numeric_value(val, window, cx);
        let rounded = format!("{:.*}", self.precision, self.value);
        let formatted = if rounded.parse::<f64>().ok() == Some(self.value) {
            rounded
        } else {
            self.value.to_string()
        };
        self.input
            .update(cx, |input, cx| input.set_value(formatted, cx));
    }

    fn reconcile_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.input.read(cx).value().parse::<f64>();
        if let Ok(value) = value {
            if !value.is_finite() {
                return;
            }
            self.set_numeric_value(value, window, cx);
        }
    }

    fn increment(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.disabled {
            self.reconcile_input(window, cx);
        }
        if !self.disabled && self.value < self.max {
            self.set_value(self.value + self.step, window, cx);
        }
    }

    fn decrement(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.disabled {
            self.reconcile_input(window, cx);
        }
        if !self.disabled && self.value > self.min {
            self.set_value(self.value - self.step, window, cx);
        }
    }
}

impl Focusable for InputNumber {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for InputNumber {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        if !self.initialized {
            self.set_value(self.value, window, cx);
            let owner = cx.weak_entity();
            let handle = window.window_handle();
            self.input.update(cx, |input, _| {
                input.set_on_change(move |text, cx| {
                    let Ok(value) = text.parse::<f64>() else {
                        return;
                    };
                    if !value.is_finite() {
                        return;
                    }
                    let owner = owner.clone();
                    let text = text.to_owned();
                    // Defer until the Input change callback returns, before mutating its owner
                    cx.defer(move |cx| {
                        let _ = handle.update(cx, |_, window, cx| {
                            let _ = owner.update(cx, |number, cx| {
                                if !number.disabled
                                    && number.input.read(cx).value().as_ref() == text
                                {
                                    number.set_numeric_value(value, window, cx);
                                }
                            });
                        });
                    });
                });
            });
            let focus = self.input.read(cx).focus_handle(cx);
            self._blur_subscription = Some(cx.on_blur(&focus, window, |number, window, cx| {
                number.reconcile_input(window, cx);
                number.set_value(number.value, window, cx);
            }));
            self.initialized = true;
        }

        // Keep one tab stop. Capture the field's bound actions before its caret moves.
        let row = gpui::div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(34.0))
            .rounded(px(theme.radius.md))
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .overflow_hidden()
            .capture_action(cx.listener(|this, _: &crate::input::InputUp, window, cx| {
                if !this.disabled && !this.input.read(cx).is_composing() {
                    this.increment(window, cx);
                    cx.stop_propagation();
                }
            }))
            .capture_action(
                cx.listener(|this, _: &crate::input::InputDown, window, cx| {
                    if !this.disabled && !this.input.read(cx).is_composing() {
                        this.decrement(window, cx);
                        cx.stop_propagation();
                    }
                }),
            );
        match self.controls_position {
            InputNumberControlsPosition::Horizontal => self.render_horizontal(row, &theme, cx),
            InputNumberControlsPosition::Right => self.render_right(row, &theme, cx),
        }
    }
}

impl InputNumber {
    fn render_horizontal(
        &self,
        mut row: gpui::Div,
        theme: &liora_theme::Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let icon_sz = 12.0;
        let can_inc = !self.disabled && self.value < self.max;
        let can_dec = !self.disabled && self.value > self.min;

        let mut dec_btn = gpui::div()
            .id(("input-number-decrement", cx.entity().entity_id().as_u64()))
            .debug_selector(|| "input-number-decrement".into())
            .flex()
            .items_center()
            .justify_center()
            .w(px(32.0))
            .h_full()
            .bg(theme.neutral.hover)
            .border_color(theme.neutral.border)
            .border_r_1();

        if can_dec {
            dec_btn = dec_btn
                .cursor_pointer()
                .hover(|s| s.bg(theme.neutral.border))
                .active(|style| style.opacity(0.72))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.decrement(window, cx);
                    cx.stop_propagation();
                }));
        } else {
            dec_btn = dec_btn.cursor_not_allowed().opacity(0.5);
        }

        row = row.child(
            dec_btn.child(
                Icon::new(IconName::Minus)
                    .size(px(icon_sz))
                    .color(if can_dec {
                        theme.neutral.text_1
                    } else {
                        theme.neutral.text_disabled
                    }),
            ),
        );
        row = row.child(gpui::div().flex_1().child(self.input.clone()));

        let mut inc_btn = gpui::div()
            .id(("input-number-increment", cx.entity().entity_id().as_u64()))
            .debug_selector(|| "input-number-increment".into())
            .flex()
            .items_center()
            .justify_center()
            .w(px(32.0))
            .h_full()
            .bg(theme.neutral.hover)
            .border_color(theme.neutral.border)
            .border_l_1();

        if can_inc {
            inc_btn = inc_btn
                .cursor_pointer()
                .hover(|s| s.bg(theme.neutral.border))
                .active(|style| style.opacity(0.72))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.increment(window, cx);
                    cx.stop_propagation();
                }));
        } else {
            inc_btn = inc_btn.cursor_not_allowed().opacity(0.5);
        }

        row = row.child(
            inc_btn.child(
                Icon::new(IconName::Plus)
                    .size(px(icon_sz))
                    .color(if can_inc {
                        theme.neutral.text_1
                    } else {
                        theme.neutral.text_disabled
                    }),
            ),
        );

        row
    }

    fn render_right(
        &self,
        mut row: gpui::Div,
        theme: &liora_theme::Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let icon_sz = 10.0;
        let can_inc = !self.disabled && self.value < self.max;
        let can_dec = !self.disabled && self.value > self.min;

        row = row.child(gpui::div().flex_1().child(self.input.clone()));

        let mut controls = gpui::div()
            .flex()
            .flex_col()
            .w(px(32.0))
            .h_full()
            .border_color(theme.neutral.border)
            .border_l_1();

        let mut inc_btn = gpui::div()
            .id(("input-number-increment", cx.entity().entity_id().as_u64()))
            .debug_selector(|| "input-number-increment".into())
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.neutral.hover)
            .border_color(theme.neutral.border)
            .border_b_1();

        if can_inc {
            inc_btn = inc_btn
                .cursor_pointer()
                .hover(|s| s.bg(theme.neutral.border))
                .active(|style| style.opacity(0.72))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.increment(window, cx);
                    cx.stop_propagation();
                }));
        } else {
            inc_btn = inc_btn.cursor_not_allowed().opacity(0.5);
        }

        let mut dec_btn = gpui::div()
            .id(("input-number-decrement", cx.entity().entity_id().as_u64()))
            .debug_selector(|| "input-number-decrement".into())
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.neutral.hover);

        if can_dec {
            dec_btn = dec_btn
                .cursor_pointer()
                .hover(|s| s.bg(theme.neutral.border))
                .active(|style| style.opacity(0.72))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.decrement(window, cx);
                    cx.stop_propagation();
                }));
        } else {
            dec_btn = dec_btn.cursor_not_allowed().opacity(0.5);
        }

        controls = controls.child(
            inc_btn.child(
                Icon::new(IconName::ChevronUp)
                    .size(px(icon_sz))
                    .color(if can_inc {
                        theme.neutral.text_1
                    } else {
                        theme.neutral.text_disabled
                    }),
            ),
        );
        controls =
            controls.child(
                dec_btn.child(Icon::new(IconName::ChevronDown).size(px(icon_sz)).color(
                    if can_dec {
                        theme.neutral.text_1
                    } else {
                        theme.neutral.text_disabled
                    },
                )),
            );

        row = row.child(controls);

        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{EntityInputHandler, MouseButton, TestAppContext, VisualTestContext, size};
    use std::{cell::RefCell, rc::Rc};

    struct Surface(Entity<InputNumber>);
    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div().w_full().child(self.0.clone())
        }
    }

    fn render_with_public_bounds(
        configure: impl FnOnce(InputNumber) -> InputNumber,
        expected_bounds: (f64, f64),
        expected_text: &str,
    ) -> Result<(), String> {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let number = app.new(|cx| configure(InputNumber::new(20.0, cx).min(0.0).max(10.0)));
        let handle = app.open_window(size(px(400.), px(200.)), |_, _| Surface(number.clone()));
        app.update_window(handle.into(), |_, window, cx| {
            window.draw(cx);
            let number = number.read(cx);
            assert!(number.initialized);
            assert_eq!((number.min, number.max), expected_bounds);
            assert_eq!(number.value, expected_bounds.1);
            assert_eq!(number.input.read(cx).value().as_ref(), expected_text);
        })
        .map_err(|error| error.to_string())
    }

    #[test]
    fn change_callback_can_reborrow_its_number() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let recorded = changes.clone();
        let number = app.new(|cx| {
            let owner = cx.weak_entity();
            InputNumber::new(4.0, cx)
                .max(3.0)
                .on_change(move |value, _, cx| {
                    // A host can update the original number before returning from the callback.
                    owner
                        .update(cx, |number, cx| {
                            assert_eq!(number.value, value);
                            cx.notify();
                        })
                        .unwrap();
                    recorded.borrow_mut().push(value);
                })
        });
        let handle = app.open_window(size(px(400.), px(200.)), |_, _| Surface(number.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        assert_eq!(*changes.borrow(), [3.0]);
        let decrease = window
            .debug_bounds("input-number-decrement")
            .unwrap()
            .center();
        window.simulate_click(decrease, gpui::Modifiers::none());
        // GPUI dispatches blur only for a previously active, rendered focus path.
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        window.update(|window, cx| {
            window.focus(&number.read(cx).focus_handle(cx), cx);
            window.draw(cx);
        });
        window.simulate_keystrokes("ctrl-a");
        window.simulate_input("1");
        assert_eq!(*changes.borrow(), [3.0, 2.0, 1.0]);
        window.update(|window, cx| {
            // Blur must reconcile an unreported draft before notifying the host.
            let input = number.read(cx).input.clone();
            input.update(cx, |input, cx| input.set_value("2.", cx));
            window.blur(cx);
        });
        window.update(|window, cx| window.draw(cx));
        assert_eq!(*changes.borrow(), [3.0, 2.0, 1.0, 2.0]);
    }

    #[test]
    fn stepper_commits_on_release_and_arrows_use_the_input_focus() {
        for controls in [
            InputNumberControlsPosition::Horizontal,
            InputNumberControlsPosition::Right,
        ] {
            let mut app = TestAppContext::single();
            app.update(crate::init_liora);
            let changes = Rc::new(RefCell::new(Vec::new()));
            let recorded = changes.clone();
            let number = app.new(|cx| {
                InputNumber::new(1.0, cx)
                    .min(0.0)
                    .max(2.0)
                    .controls_position(controls)
                    .on_change(move |value, _, _| recorded.borrow_mut().push(value))
            });
            let handle = app.open_window(size(px(400.), px(200.)), |_, _| Surface(number.clone()));
            let mut window = VisualTestContext::from_window(handle.into(), &app);
            let draw = |window: &mut VisualTestContext| window.update(|window, cx| window.draw(cx));
            draw(&mut window);
            let plus = window
                .debug_bounds("input-number-increment")
                .unwrap()
                .center();
            let outside = gpui::point(px(200.), px(140.));
            let mods = gpui::Modifiers::none();
            window.simulate_mouse_down(plus, MouseButton::Left, mods);
            assert!(changes.borrow().is_empty());
            window.simulate_mouse_move(outside, MouseButton::Left, mods);
            window.simulate_mouse_up(outside, MouseButton::Left, mods);
            assert!(changes.borrow().is_empty());
            window.simulate_mouse_down(plus, MouseButton::Right, mods);
            window.simulate_mouse_up(plus, MouseButton::Right, mods);
            assert!(changes.borrow().is_empty());
            window.simulate_click(plus, mods);
            draw(&mut window);
            window.update(|window, cx| {
                assert!(!number.read(cx).focus_handle(cx).is_focused(window));
                window.focus(&number.read(cx).focus_handle(cx), cx);
            });
            // The same field accepts text and handles the unmodified step actions.
            window.simulate_keystrokes("up down down down up");
            window.update(|window, cx| {
                assert!(number.read(cx).focus_handle(cx).is_focused(window));
                assert!(window.last_input_was_keyboard());
                assert_eq!(number.read(cx).input.read(cx).value().as_ref(), "1");
            });
            window.update(|window, cx| {
                // Candidate navigation must leave the active preedit intact.
                let input = number.read(cx).input.clone();
                input.update(cx, |input, cx| {
                    input.replace_and_mark_text_in_range(Some(0..1), "1", None, window, cx);
                });
            });
            window.simulate_keystrokes("up down");
            window.update(|_, cx| assert!(number.read(cx).input.read(cx).is_composing()));
            assert_eq!(*changes.borrow(), [2.0, 1.0, 0.0, 1.0]);
        }
    }

    #[test]
    fn pointer_steppers_respect_bounds_without_duplicate_changes() {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let observed = changes.clone();
        let number = app.new(|cx| {
            InputNumber::new(1.0, cx)
                .min(0.0)
                .max(1.0)
                .step(1.0)
                .precision(0)
                .controls_position(InputNumberControlsPosition::Horizontal)
                .on_change(move |value, _, _| observed.borrow_mut().push(value))
        });
        let handle = app.open_window(size(px(400.0), px(200.0)), |_, _| Surface(number.clone()));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));

        let steps: [(&str, f64, &str, &[f64]); 4] = [
            ("input-number-increment", 1.0, "1", &[]),
            ("input-number-decrement", 0.0, "0", &[0.0]),
            ("input-number-decrement", 0.0, "0", &[0.0]),
            ("input-number-increment", 1.0, "1", &[0.0, 1.0]),
        ];
        for (selector, value, text, expected_changes) in steps {
            let bounds = window.debug_bounds(selector).unwrap();
            assert!(bounds.size.width > px(0.0) && bounds.size.height > px(0.0));
            window.simulate_mouse_down(bounds.center(), MouseButton::Left, gpui::Modifiers::none());
            window.simulate_mouse_up(bounds.center(), MouseButton::Left, gpui::Modifiers::none());
            window.update(|window, cx| {
                window.draw(cx);
                let number = number.read(cx);
                assert_eq!(number.value, value);
                assert_eq!(number.input.read(cx).value().as_ref(), text);
            });
            assert_eq!(changes.borrow().as_slice(), expected_changes);
        }
        app.quit();
    }

    #[test]
    fn public_pointer_steps_obey_bounds_and_disabled_in_both_layouts() -> Result<(), &'static str> {
        for right in [false, true] {
            for disabled in [false, true] {
                let mut app = TestAppContext::single();
                app.update(crate::init_liora);
                let calls = Rc::new(RefCell::new(Vec::new()));
                let recorded = calls.clone();
                let number = app.new(|cx| {
                    InputNumber::new(1.0, cx)
                        .min(0.0)
                        .max(2.0)
                        .disabled(disabled, cx)
                        .controls_position(if right {
                            InputNumberControlsPosition::Right
                        } else {
                            InputNumberControlsPosition::Horizontal
                        })
                        .on_change(move |value, _, _| recorded.borrow_mut().push(value))
                });
                let handle =
                    app.open_window(size(px(400.0), px(200.0)), |_, _| Surface(number.clone()));
                let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
                let draw = |window: &mut gpui::VisualTestContext| {
                    window.update(|window, cx| window.draw(cx));
                };
                draw(&mut window);
                let increment = window
                    .debug_bounds("input-number-increment")
                    .ok_or("missing increment button")?
                    .center();
                let decrement = window
                    .debug_bounds("input-number-decrement")
                    .ok_or("missing decrement button")?
                    .center();
                if right {
                    assert!(increment.y < decrement.y);
                } else {
                    assert!(decrement.x < increment.x);
                }
                for position in [increment, increment, decrement, decrement, decrement] {
                    window.simulate_click(position, gpui::Modifiers::none());
                    draw(&mut window);
                }
                assert_eq!(
                    *calls.borrow(),
                    if disabled {
                        vec![]
                    } else {
                        vec![2.0, 1.0, 0.0]
                    }
                );
                window.update(|window, cx| {
                    window.focus(&number.read(cx).focus_handle(cx), cx);
                });
                window.simulate_keystrokes("ctrl-a");
                window.simulate_input("2");
                if disabled {
                    window.simulate_keystrokes("up down");
                }
                draw(&mut window);
                window.update(|_, cx| {
                    let expected = if disabled { 1.0 } else { 2.0 };
                    assert_eq!(number.read(cx).value, expected);
                    assert_eq!(
                        number.read(cx).input.read(cx).value().parse::<f64>(),
                        Ok(expected)
                    );
                });
                assert_eq!(
                    *calls.borrow(),
                    if disabled {
                        vec![]
                    } else {
                        vec![2.0, 1.0, 0.0, 2.0]
                    }
                );
                app.quit();
            }
        }
        Ok(())
    }

    #[test]
    fn invalid_public_bounds_preserve_valid_constraints_on_render() -> Result<(), String> {
        for (min, max) in [
            (20.0, -1.0),
            (f64::NAN, f64::NAN),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
            (f64::INFINITY, f64::INFINITY),
        ] {
            render_with_public_bounds(|number| number.min(min), (0.0, 10.0), "10")?;
            render_with_public_bounds(|number| number.max(max), (0.0, 10.0), "10")?;
        }
        Ok(())
    }

    #[test]
    fn finite_ordered_and_equal_public_bounds_render_clamped_values() -> Result<(), String> {
        for (min, max, text) in [
            (0.0, 10.0, "10"),
            (2.0, 8.0, "8"),
            (0.0, 0.0, "0"),
            (10.0, 10.0, "10"),
        ] {
            render_with_public_bounds(|number| number.min(min).max(max), (min, max), text)?;
        }
        Ok(())
    }

    #[test]
    fn decimal_endpoints_survive_initialization_steps_drafts_and_blur() -> Result<(), String> {
        for (endpoint, adjacent, text, lower) in
            [(0.29, 0.28, "0.29", false), (0.07, 0.08, "0.07", true)]
        {
            let mut app = TestAppContext::single();
            app.update(crate::init_liora);
            let number = app.new(|cx| {
                let number = InputNumber::new(endpoint, cx).precision(2).step(0.01);
                if lower {
                    number.min(endpoint).max(1.0)
                } else {
                    number.min(0.0).max(endpoint)
                }
            });
            let handle = app.open_window(size(px(400.), px(200.)), |_, _| Surface(number.clone()));
            app.update_window(handle.into(), |_, window, cx| {
                window.draw(cx);
                assert_eq!(number.read(cx).value, endpoint);
                assert_eq!(number.read(cx).input.read(cx).value().as_ref(), text);
                number.update(cx, |number, cx| {
                    if lower {
                        number.increment(window, cx);
                    } else {
                        number.decrement(window, cx);
                    }
                });
                assert_eq!(number.read(cx).value, adjacent);
                number.update(cx, |number, cx| {
                    if lower {
                        number.decrement(window, cx);
                    } else {
                        number.increment(window, cx);
                    }
                });
                assert_eq!(number.read(cx).value, endpoint);
                assert_eq!(number.read(cx).input.read(cx).value().as_ref(), text);
                window.focus(&number.read(cx).focus_handle(cx), cx);
            })
            .map_err(|error| error.to_string())?;
            app.update_window(handle.into(), |_, window, cx| {
                let input = number.read(cx).input.clone();
                input.update(cx, |input, cx| {
                    let len = input.value().encode_utf16().count();
                    input.replace_text_in_range(Some(0..len), text, window, cx);
                });
            })
            .map_err(|error| error.to_string())?;
            app.update_window(handle.into(), |_, window, cx| {
                assert_eq!(number.read(cx).value, endpoint);
                assert_eq!(number.read(cx).input.read(cx).value().as_ref(), text);
                window.blur(cx);
            })
            .map_err(|error| error.to_string())?;
            app.update_window(handle.into(), |_, _, cx| {
                assert_eq!(number.read(cx).value, endpoint);
                assert_eq!(number.read(cx).input.read(cx).value().as_ref(), text);
            })
            .map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    #[test]
    fn manual_drafts_update_numeric_steps_without_rewriting_text_or_duplicate_zero()
    -> Result<(), String> {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let recorded = changes.clone();
        let number = app.new(|cx| {
            InputNumber::new(1.23, cx)
                .precision(2)
                .step(0.01)
                .min(-10.0)
                .max(10.0)
                .on_change(move |value, _, _| recorded.borrow_mut().push(value))
        });
        let handle = app.open_window(size(px(400.), px(200.)), |_, _| Surface(number.clone()));
        app.update_window(handle.into(), |_, window, cx| {
            window.draw(cx);
        })
        .map_err(|error| error.to_string())?;
        for text in ["-", ".", "2.", "2.345", "0", "0"] {
            app.update_window(handle.into(), |_, window, cx| {
                let input = number.read(cx).input.clone();
                input.update(cx, |input, cx| {
                    let len = input.value().encode_utf16().count();
                    input.replace_text_in_range(Some(0..len), text, window, cx);
                });
            })
            .map_err(|error| error.to_string())?;
            app.update_window(handle.into(), |_, _, cx| {
                assert_eq!(number.read(cx).input.read(cx).value().as_ref(), text);
            })
            .map_err(|error| error.to_string())?;
        }
        assert_eq!(*changes.borrow(), vec![2.0, 2.35, 0.0]);
        app.update_window(handle.into(), |_, window, cx| {
            number.update(cx, |number, cx| number.increment(window, cx));
            assert_eq!(number.read(cx).value, 0.01);
            assert_eq!(number.read(cx).input.read(cx).value().as_ref(), "0.01");
        })
        .map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn newer_replacement_wins_over_deferred_edit_and_bounds_match_display() -> Result<(), String> {
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let number = app.new(|cx| {
            InputNumber::new(0.01, cx)
                .precision(2)
                .step(0.01)
                .min(0.005)
                .max(0.025)
        });
        let handle = app.open_window(size(px(400.), px(200.)), |_, _| Surface(number.clone()));
        app.update_window(handle.into(), |_, window, cx| {
            window.draw(cx);
            let input = number.read(cx).input.clone();
            input.update(cx, |input, cx| {
                let len = input.value().encode_utf16().count();
                input.replace_text_in_range(Some(0..len), "0.015", window, cx);
            });
            number.update(cx, |number, cx| number.increment(window, cx));
            assert_eq!(number.read(cx).value, 0.02);
            number.update(cx, |number, cx| number.set_value(0.01, window, cx));
            input.update(cx, |input, cx| {
                let len = input.value().encode_utf16().count();
                input.replace_text_in_range(Some(0..len), "0.005", window, cx);
            });
            number.update(cx, |number, cx| number.set_value(0.02, window, cx));
        })
        .map_err(|error| error.to_string())?;
        app.update_window(handle.into(), |_, window, cx| {
            assert_eq!(number.read(cx).value, 0.02);
            assert_eq!(number.read(cx).input.read(cx).value().as_ref(), "0.02");
            number.update(cx, |number, cx| number.decrement(window, cx));
            assert_eq!(number.read(cx).value, 0.01);
            number.update(cx, |number, cx| number.decrement(window, cx));
            assert_eq!(number.read(cx).value, 0.01);
            assert_eq!(number.read(cx).input.read(cx).value().as_ref(), "0.01");
            number.update(cx, |number, cx| {
                number.min = 0.005;
                number.max = 0.006;
                number.set_value(0.005, window, cx);
            });
            assert_eq!(
                number.read(cx).input.read(cx).value().parse::<f64>(),
                Ok(number.read(cx).value)
            );
        })
        .map_err(|error| error.to_string())?;
        Ok(())
    }

    #[test]
    fn unmounting_input_number_releases_entity_and_blur_subscription() -> Result<(), String> {
        struct Host {
            field: Option<Entity<InputNumber>>,
        }
        impl Render for Host {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                gpui::div().children(self.field.clone())
            }
        }
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let number = app.new(|cx| InputNumber::new(10.0, cx));
        let weak_number = number.downgrade();
        let weak_input = app.read(|cx| number.read(cx).input.downgrade());
        let handle = app.open_window(size(px(320.), px(120.)), |_, _| Host {
            field: Some(number.clone()),
        });
        drop(number);
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        handle
            .update(&mut window, |host, _, cx| {
                host.field = None;
                cx.notify();
            })
            .map_err(|error| error.to_string())?;
        window.update(|window, cx| window.draw(cx));
        app.run_until_parked();
        assert!(weak_number.upgrade().is_none(), "InputNumber leaked");
        assert!(weak_input.upgrade().is_none(), "inner Input leaked");
        app.quit();
        Ok(())
    }
}
