//! Segmented module.
//!
//! This public module implements the Liora segmented control for compact mutually exclusive choices. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy.
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes.
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate.

use gpui::{AnimationExt, Bounds, Pixels, SpringAnimation, SpringConfig};
use gpui::{
    App, Context, FocusHandle, IntoElement, Render, Role, SharedString, Window, div, prelude::*, px,
};
use liora_core::{Config, LocalizedText};
use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

type ChangeCallback = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// Fluent native GPUI component for rendering Liora segmented option.
pub struct SegmentedOption {
    /// User-facing label rendered for this item.
    pub label: LocalizedText,
    /// Machine-readable value represented by this item.
    pub value: SharedString,
    /// Whether user interaction is disabled for this item.
    pub disabled: bool,
}

impl SegmentedOption {
    /// Creates `SegmentedOption` initialized from the supplied label, and value.
    pub fn new(label: impl Into<LocalizedText>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            disabled: false,
        }
    }

    /// Toggles the disabled state and suppresses user interaction when enabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Fluent native GPUI component for rendering Liora segmented.
pub struct Segmented {
    id: SharedString,
    options: Vec<SegmentedOption>,
    value: Option<SharedString>,
    selected_index: Option<usize>,
    focus: Vec<Option<FocusHandle>>,
    block: bool,
    on_change: Option<ChangeCallback>,
}

impl Segmented {
    /// Creates `Segmented` that renders the supplied options collection.
    pub fn new(options: Vec<SegmentedOption>) -> Self {
        let first_value = options.first().map(|o| o.value.clone());
        Self {
            id: liora_core::unique_id("segmented"),
            selected_index: (!options.is_empty()).then_some(0),
            focus: Vec::new(),
            options,
            value: first_value,
            block: false,
            on_change: None,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the initial selection to the first option with this value.
    /// A missing value leaves every option unselected until a match is available.
    pub fn value(mut self, val: impl Into<SharedString>) -> Self {
        self.assign_value(val.into());
        self
    }

    /// Synchronizes the selection without moving focus or firing `on_change`.
    /// Disabled options are valid host selections. A repeated value keeps the
    /// selected occurrence when multiple options share the same value.
    pub fn set_value(&mut self, val: impl Into<SharedString>, cx: &mut Context<Self>) {
        let value = val.into();
        if self.value.as_ref() != Some(&value) {
            self.assign_value(value);
            cx.notify();
        }
    }

    fn assign_value(&mut self, value: SharedString) {
        // Keep unmatched values so a later set_options can restore the selection.
        self.selected_index = self.options.iter().position(|option| option.value == value);
        self.value = Some(value);
    }

    /// Makes the component occupy the available inline width.
    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    /// Registers a callback that runs when change occurs.
    pub fn on_change(mut self, f: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Updates the stored on change value and keeps the existing component identity.
    pub fn set_on_change(&mut self, f: impl Fn(SharedString, &mut Window, &mut App) + 'static) {
        self.on_change = Some(Rc::new(f));
    }

    /// Replaces options while preserving the selected value when possible.
    pub fn set_options(&mut self, options: Vec<SegmentedOption>) {
        let current = self.value.clone();
        self.value = current
            .filter(|value| options.iter().any(|option| &option.value == value))
            .or_else(|| options.first().map(|option| option.value.clone()));

        // Queues match value + occurrence only when options change, including duplicates.
        let mut previous: HashMap<_, VecDeque<_>> = HashMap::new();
        let mut handles = self.focus.drain(..);
        for (index, option) in self.options.iter().enumerate() {
            previous
                .entry(&option.value)
                .or_default()
                .push_back((index, handles.next().flatten()));
        }
        drop(handles);
        self.focus.reserve(options.len());
        let mut selected_index = None;
        for (index, option) in options.iter().enumerate() {
            let focus = previous
                .get_mut(&option.value)
                .and_then(VecDeque::pop_front)
                .and_then(|(old_index, focus)| {
                    if self.selected_index == Some(old_index) {
                        selected_index = Some(index);
                    }
                    focus
                });
            self.focus.push(focus);
        }
        self.selected_index = selected_index.or_else(|| {
            options
                .iter()
                .position(|option| Some(&option.value) == self.value.as_ref())
        });
        drop(previous);
        self.options = options;
    }

    fn dispatch_selection(
        owner: &gpui::WeakEntity<Self>,
        focus: &FocusHandle,
        key: Option<&str>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let change = owner.update(cx, |this, cx| {
            let index = this
                .focus
                .iter()
                .position(|handle| handle.as_ref() == Some(focus))?;
            if this.options[index].disabled {
                return None;
            }
            let target = if let Some(key) = key {
                this.move_focus(index, key, window, cx)?
            } else {
                index
            };
            this.select_option(target, cx)
        });
        if let Ok(Some((callback, value))) = change {
            callback(value, window, cx);
        }
    }

    fn select_option(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Option<(ChangeCallback, SharedString)> {
        if self.selected_index == Some(index) {
            return None;
        }
        let option = &self.options[index];
        let value = option.value.clone();
        let changed_value = self.value.as_ref() != Some(&value);
        self.selected_index = Some(index);
        self.value = Some(value.clone());
        cx.notify();
        if changed_value {
            self.on_change.clone().map(|callback| (callback, value))
        } else {
            None
        }
    }

    fn move_focus(
        &self,
        index: usize,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let len = self.options.len();
        let target = match key {
            "left" | "up" => (1..=len)
                .map(|offset| (index + len - offset) % len)
                .find(|&index| !self.options[index].disabled),
            "right" | "down" => (1..=len)
                .map(|offset| (index + offset) % len)
                .find(|&index| !self.options[index].disabled),
            "home" => self.options.iter().position(|option| !option.disabled),
            "end" => self.options.iter().rposition(|option| !option.disabled),
            _ => return None,
        };
        if let Some(focus) = target.and_then(|target| self.focus[target].as_ref()) {
            focus.focus(window, cx);
        }
        cx.stop_propagation();
        target
    }
}

// Capture only the two neighboring options during prepaint. Their current bounds
// include padding, translation, block layout and variable-width localized text.
#[derive(Default)]
struct SelectionPlate {
    position: Cell<f32>,
    left: Cell<Bounds<Pixels>>,
    right: Cell<Bounds<Pixels>>,
}

impl SelectionPlate {
    fn measure(&self, index: usize, bounds: Bounds<Pixels>) {
        let position = self.position.get();
        if index == position.floor() as usize {
            self.left.set(bounds);
        }
        if index == position.ceil() as usize {
            self.right.set(bounds);
        }
    }

    fn bounds(&self) -> Bounds<Pixels> {
        let mut bounds = self.left.get();
        let right = self.right.get();
        let fraction = self.position.get().fract();
        bounds.origin.x += (right.origin.x - bounds.origin.x) * fraction;
        bounds.size.width += (right.size.width - bounds.size.width) * fraction;
        bounds
    }
}

impl Render for Segmented {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        self.focus.resize_with(self.options.len(), || None);
        for focus in &mut self.focus {
            focus.get_or_insert_with(|| cx.focus_handle());
        }
        let entry = self
            .focus
            .iter()
            .enumerate()
            .find(|(index, focus)| {
                !self.options[*index].disabled
                    && focus.as_ref().is_some_and(|focus| focus.is_focused(window))
            })
            .map(|(index, _)| index)
            .or_else(|| {
                self.selected_index
                    .filter(|&index| !self.options[index].disabled)
            })
            .or_else(|| self.options.iter().position(|option| !option.disabled));

        let plate = Rc::new(SelectionPlate::default());
        let last = self.options.len().saturating_sub(1) as f32;
        div()
            .id(self.id.clone())
            .relative()
            .role(Role::RadioGroup)
            .flex()
            .flex_row()
            .items_center()
            .p(px(2.0))
            .gap(px(2.0))
            .bg(theme.neutral.hover)
            .rounded(px(theme.radius.md))
            .when(self.block, |s| s.w_full())
            .when_some(self.selected_index, |group, selected| {
                let measure = plate.clone();
                let paint = plate.clone();
                // The plate sits outside the option, so mirror its disabled opacity.
                let color = if self.options[selected].disabled {
                    theme.neutral.card.opacity(0.5)
                } else {
                    theme.neutral.card
                };
                let radius = px(theme.radius.sm);
                // Aim for a 166 ms handoff at one option of travel. GPUI preserves
                // velocity on reversal and resolves reduced motion in the same frame.
                let slide = SpringAnimation::new(SpringConfig::new(1600., 80., 1.))
                    .to(selected as f32)
                    .with_epsilon(0.01);
                group.child(
                    gpui::canvas(
                        |_, _, _| (),
                        move |_, (), window, _| {
                            window
                                .paint_quad(gpui::fill(paint.bounds(), color).corner_radii(radius));
                        },
                    )
                    .absolute()
                    .inset_0()
                    .with_spring(
                        "selection-plate",
                        slide,
                        move |canvas, position| {
                            // The host can replace the options while the plate is moving.
                            measure.position.set(position.clamp(0., last));
                            canvas
                        },
                    ),
                )
            })
            .children(self.options.iter().enumerate().map(|(i, opt)| {
                let is_active = self.selected_index == Some(i);
                let label = opt.label.resolve(cx);
                let focus = self.focus[i]
                    .as_ref()
                    .expect("render initialized every option focus")
                    .clone()
                    .tab_stop(entry == Some(i));
                let disabled = opt.disabled;

                let option = div()
                    .id(&focus)
                    .role(Role::RadioButton)
                    .aria_label(label.clone())
                    .aria_toggled(is_active.into())
                    .when(disabled, |option| {
                        option.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
                    })
                    .when(!disabled, |option| {
                        option.track_focus(&focus).on_key_down({
                            let focus = focus.clone();
                            let owner = cx.weak_entity();
                            move |event: &gpui::KeyDownEvent, window, cx| {
                                if !event.keystroke.modifiers.modified() {
                                    Self::dispatch_selection(
                                        &owner,
                                        &focus,
                                        Some(&event.keystroke.key),
                                        window,
                                        cx,
                                    );
                                }
                            }
                        })
                    })
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(28.0))
                    .px_3()
                    .rounded(px(theme.radius.sm))
                    .when(self.block, |s| s.flex_1())
                    .when(is_active, |s| s.text_color(theme.neutral.text_1))
                    .when(!is_active && !disabled, |s| {
                        s.text_color(theme.neutral.text_2).hover(|s| {
                            s.cursor_pointer()
                                .bg(theme.neutral.card.opacity(0.6))
                                .text_color(theme.neutral.text_1)
                        })
                    })
                    .when(disabled, |s| {
                        s.text_color(theme.neutral.text_3)
                            .opacity(0.5)
                            .cursor_not_allowed()
                    })
                    .when(!disabled, |s| {
                        s.cursor_pointer().on_click({
                            let focus = focus.clone();
                            let owner = cx.weak_entity();
                            move |_, window, cx| {
                                Self::dispatch_selection(&owner, &focus, None, window, cx);
                            }
                        })
                    })
                    .child(
                        gpui::canvas(
                            {
                                let plate = plate.clone();
                                move |bounds, _, _| plate.measure(i, bounds)
                            },
                            {
                                let focus = focus.clone();
                                let color = theme.primary.base;
                                move |bounds, (), window, _| {
                                    if !disabled
                                        && focus.is_focused(window)
                                        && window.last_input_was_keyboard()
                                    {
                                        window.paint_quad(gpui::outline(
                                            bounds,
                                            color,
                                            gpui::BorderStyle::default(),
                                        ));
                                    }
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    // Keep glyph metrics fixed while the plate moves underneath.
                    .child(div().text_sm().child(label));

                #[cfg(test)]
                let option =
                    option.debug_selector(move || format!("segmented-option-{i}-{is_active}"));

                option
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, Element, FocusHandle, Modifiers};
    use std::{cell::RefCell, rc::Rc};

    struct Surface {
        segmented: gpui::Entity<Segmented>,
        before: FocusHandle,
        after: FocusHandle,
    }

    impl Render for Surface {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::AppWindowFrame::new(
                "Segmented test",
                div()
                    .flex()
                    .flex_col()
                    .child(div().id("before").track_focus(&self.before).child("Before"))
                    .child(self.segmented.clone())
                    .child(div().id("after").track_focus(&self.after).child("After")),
            )
        }
    }

    fn surface(
        app: &mut gpui::TestAppContext,
        segmented: Segmented,
    ) -> (
        gpui::VisualTestContext,
        gpui::Entity<Segmented>,
        FocusHandle,
        FocusHandle,
    ) {
        app.update(crate::init_liora);
        let (segmented, before, after) = app.update(|cx| {
            (
                cx.new(|_| segmented),
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
            )
        });
        let control = segmented.clone();
        let before_focus = before.clone();
        let after_focus = after.clone();
        let root = app.add_window(move |_, _| Surface {
            segmented,
            before,
            after,
        });
        let mut window = gpui::VisualTestContext::from_window(root.into(), app);
        window.update(|window, cx| {
            window.draw(cx);
            window.focus(&before_focus, cx);
        });
        (window, control, before_focus, after_focus)
    }

    fn press(window: &mut gpui::VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            window.draw(cx);
        });
    }

    fn focused(window: &mut gpui::VisualTestContext) -> FocusHandle {
        window.update(|window, cx| {
            window
                .focused(cx)
                .expect("a rendered choice must hold focus")
        })
    }

    #[test]
    fn selection_moves_between_measured_options_without_moving_labels() {
        use std::time::Duration;

        let mut app = gpui::TestAppContext::single();
        let (mut window, control, _, _) = surface(
            &mut app,
            Segmented::new(vec![
                SegmentedOption::new("A", "a"),
                SegmentedOption::new("A wider option", "b"),
            ]),
        );
        window.update(|window, cx| {
            cx.set_reduce_motion(false);
            window.draw(cx);
        });
        let first = window.debug_bounds("segmented-option-0-true").unwrap();
        let last = window.debug_bounds("segmented-option-1-false").unwrap();
        // Inspect the actual plate separately from the logical radio selection.
        let plate = |window: &mut gpui::VisualTestContext| {
            window.update(|window, cx| {
                window.draw(cx);
                let scale = window.scale_factor();
                let color = cx.global::<Config>().theme.neutral.card;
                let quad = window
                    .painted_quads()
                    .into_iter()
                    .find(|quad| {
                        quad.background == color.into() && quad.bounds.size.height.0 == 28. * scale
                    })
                    .expect("selected option plate");
                (
                    quad.bounds.origin.x.0 / scale,
                    quad.bounds.size.width.0 / scale,
                )
            })
        };
        let from = (f32::from(first.origin.x), f32::from(first.size.width));
        let to = (f32::from(last.origin.x), f32::from(last.size.width));
        assert_eq!(plate(&mut window), from);
        press(&mut window, "tab");
        press(&mut window, "right");
        assert_eq!(window.debug_bounds("segmented-option-1-true"), Some(last));
        assert_eq!(window.debug_bounds("segmented-option-0-false"), Some(first));
        window.advance_clock(Duration::from_millis(64));
        let moving = plate(&mut window);
        assert!(from.0 < moving.0 && moving.0 < to.0);
        assert!(from.1 < moving.1 && moving.1 < to.1);
        press(&mut window, "left");
        assert_eq!(plate(&mut window), moving);
        window.update(|_, cx| cx.set_reduce_motion(true));
        assert_eq!(plate(&mut window), from);
        press(&mut window, "right");
        assert_eq!(plate(&mut window), to);

        // A host value without a corresponding option must remove the plate.
        window.update(|window, cx| {
            control.update(cx, |control, cx| control.set_value("missing", cx));
            window.draw(cx);
            let color = cx.global::<Config>().theme.neutral.card;
            assert!(!window.painted_quads().iter().any(|quad| {
                quad.background == color.into()
                    && quad.bounds.size.height.0 == 28. * window.scale_factor()
            }));
        });
        app.quit();
    }

    #[test]
    fn retained_segmented_exposes_native_radio_group() {
        let mut app = gpui::TestAppContext::single();
        let (mut window, control, _, _) = surface(
            &mut app,
            Segmented::new(vec![SegmentedOption::new("Light", "light")]),
        );
        window.update(|window, cx| {
            control.update(cx, |control, cx| {
                assert_eq!(
                    control.render(window, cx).into_element().a11y_role(),
                    Some(gpui::Role::RadioGroup),
                );
            });
        });
    }

    #[test]
    fn retained_segmented_initial_value_selects_matching_option_and_notifies_on_keyboard_change() {
        let mut app = gpui::TestAppContext::single();
        let calls = Rc::new(RefCell::new(Vec::<SharedString>::new()));
        let changes = calls.clone();
        let (mut window, _, before, after) = surface(
            &mut app,
            Segmented::new(vec![
                SegmentedOption::new("First", "first"),
                SegmentedOption::new("Second", "second"),
            ])
            .value("second")
            .on_change(move |value, _, _| changes.borrow_mut().push(value)),
        );
        assert!(window.debug_bounds("segmented-option-0-false").is_some());
        assert!(window.debug_bounds("segmented-option-1-true").is_some());
        press(&mut window, "tab");
        let selected = focused(&mut window);
        assert_ne!(selected, before);
        assert_ne!(selected, after);
        press(&mut window, "left");
        assert_eq!(*calls.borrow(), vec![SharedString::from("first")]);
        assert!(window.debug_bounds("segmented-option-0-true").is_some());
        assert!(window.debug_bounds("segmented-option-1-false").is_some());
        app.quit();
    }

    #[test]
    fn retained_segmented_keyboard_skips_disabled_and_keeps_focus_when_labels_change()
    -> Result<(), &'static str> {
        let mut app = gpui::TestAppContext::single();
        let calls = Rc::new(RefCell::new(Vec::<SharedString>::new()));
        let (mut window, control, before, after) = surface(
            &mut app,
            Segmented::new(vec![
                SegmentedOption::new("Light", "light"),
                SegmentedOption::new("Dark", "dark").disabled(true),
                SegmentedOption::new("System", "system"),
            ]),
        );
        window.update(|_, cx| {
            control.update(cx, |control, cx| {
                let owner = cx.weak_entity();
                let calls = calls.clone();
                control.set_on_change(move |value, _, cx| {
                    calls.borrow_mut().push(value);
                    owner
                        .update(cx, |control, cx| {
                            control.set_options(vec![
                                SegmentedOption::new("浅色", "light"),
                                SegmentedOption::new("深色", "dark").disabled(true),
                                SegmentedOption::new("跟随系统", "system"),
                            ]);
                            cx.notify();
                        })
                        .unwrap();
                });
            });
        });
        press(&mut window, "tab");
        let light = focused(&mut window);
        assert_ne!(light, after, "Tab must enter the retained choice group");
        assert_ne!(light, before);
        press(&mut window, "right");
        let system = focused(&mut window);
        assert_ne!(system, light, "Right must skip the disabled middle choice");
        assert_eq!(calls.borrow().as_slice(), &[SharedString::from("system")]);
        press(&mut window, "space");
        press(&mut window, "enter");
        assert_eq!(calls.borrow().len(), 1, "reselecting must not notify");
        let disabled = window
            .debug_bounds("segmented-option-1-false")
            .ok_or("disabled segmented option bounds are missing before click rejection")?;
        window.simulate_click(disabled.center(), Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            calls.borrow().len(),
            1,
            "disabled pointer choice must not notify"
        );
        assert_eq!(focused(&mut window), system);
        press(&mut window, "right");
        assert_eq!(
            focused(&mut window),
            light,
            "Right must wrap to the first choice"
        );
        press(&mut window, "left");
        assert_eq!(focused(&mut window), system);
        press(&mut window, "home");
        assert_eq!(focused(&mut window), light);
        press(&mut window, "end");
        assert_eq!(focused(&mut window), system);
        let changes = calls.borrow().len();
        press(&mut window, "ctrl-left");
        assert_eq!(
            calls.borrow().as_slice(),
            &["system", "light", "system", "light", "system"].map(SharedString::from)
        );
        assert_eq!(
            focused(&mut window),
            system,
            "label replacement must retain focus"
        );
        assert_eq!(calls.borrow().len(), changes);
        press(&mut window, "tab");
        assert_eq!(focused(&mut window), after, "one Tab must exit the group");
        press(&mut window, "shift-tab");
        assert_eq!(
            focused(&mut window),
            system,
            "reverse entry must use the selected choice"
        );
        press(&mut window, "shift-tab");
        assert_eq!(focused(&mut window), before);
        let selected = window
            .debug_bounds("segmented-option-2-true")
            .ok_or("selected segmented option bounds are missing before click focus")?;
        window.simulate_click(selected.center(), Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            focused(&mut window),
            system,
            "clicking the selected choice must focus it"
        );
        assert_eq!(calls.borrow().len(), changes);
        let first = window
            .debug_bounds("segmented-option-0-false")
            .ok_or("first segmented option bounds are missing before selection")?;
        window.simulate_click(first.center(), Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(focused(&mut window), light);
        assert!(window.debug_bounds("segmented-option-0-true").is_some());
        assert_eq!(calls.borrow().len(), changes + 1);
        assert_eq!(calls.borrow().last().unwrap().as_ref(), "light");
        Ok(())
    }

    #[test]
    fn host_selection_is_silent_and_preserves_focus_and_duplicate_occurrence() {
        let mut app = gpui::TestAppContext::single();
        let calls = Rc::new(RefCell::new(Vec::<SharedString>::new()));
        let changes = calls.clone();
        let (mut window, control, before, _) = surface(
            &mut app,
            Segmented::new(vec![
                SegmentedOption::new("Daily", "day"),
                SegmentedOption::new("Weekly", "week"),
                SegmentedOption::new("Alias", "week"),
                SegmentedOption::new("Archived", "archived").disabled(true),
            ])
            .on_change(move |value, _, _| changes.borrow_mut().push(value)),
        );
        let set = |window: &mut gpui::VisualTestContext, value: &'static str| {
            window.update(|window, cx| {
                control.update(cx, |control, cx| control.set_value(value, cx));
                window.draw(cx);
            });
        };
        set(&mut window, "week");
        assert_eq!(focused(&mut window), before);
        assert!(window.debug_bounds("segmented-option-1-true").is_some());
        press(&mut window, "tab");
        press(&mut window, "right");
        let alias = focused(&mut window);
        // Host echo must keep the exact option chosen with the keyboard.
        set(&mut window, "week");
        assert!(window.debug_bounds("segmented-option-2-true").is_some());
        set(&mut window, "archived");
        assert!(window.debug_bounds("segmented-option-3-true").is_some());
        set(&mut window, "missing");
        assert!(window.debug_bounds("segmented-option-3-false").is_some());
        assert_eq!(focused(&mut window), alias);
        assert!(calls.borrow().is_empty());
        press(&mut window, "space");
        assert_eq!(calls.borrow().as_slice(), &[SharedString::from("week")]);
        app.quit();
    }

    #[test]
    fn retained_segmented_duplicate_values_still_select_exactly_one_choice() {
        let mut app = gpui::TestAppContext::single();
        let calls = Rc::new(RefCell::new(Vec::<SharedString>::new()));
        let changes = calls.clone();
        let (mut window, control, _, _) = surface(
            &mut app,
            Segmented::new(vec![
                SegmentedOption::new("First alias", "same"),
                SegmentedOption::new("Second alias", "same"),
            ])
            .on_change(move |value, _, _| changes.borrow_mut().push(value)),
        );
        assert!(window.debug_bounds("segmented-option-0-true").is_some());
        assert!(
            window.debug_bounds("segmented-option-1-false").is_some(),
            "equal serialized values must not mark two radio choices selected",
        );
        press(&mut window, "tab");
        press(&mut window, "right");
        assert!(window.debug_bounds("segmented-option-0-false").is_some());
        assert!(window.debug_bounds("segmented-option-1-true").is_some());
        assert!(
            calls.borrow().is_empty(),
            "an equal serialized value must not notify"
        );
        press(&mut window, "space");
        assert!(
            calls.borrow().is_empty(),
            "reselecting the same choice must not notify"
        );
        window.update(|window, cx| {
            control.update(cx, |control, cx| {
                control.set_options(vec![
                    SegmentedOption::new("第一个", "same"),
                    SegmentedOption::new("第二个", "same"),
                ]);
                cx.notify();
            });
            window.draw(cx);
        });
        assert!(window.debug_bounds("segmented-option-0-false").is_some());
        assert!(window.debug_bounds("segmented-option-1-true").is_some());
        assert!(calls.borrow().is_empty());
    }

    #[test]
    fn retained_segmented_reordering_preserves_value_occurrence_focus() {
        let mut app = gpui::TestAppContext::single();
        let calls = Rc::new(RefCell::new(Vec::<SharedString>::new()));
        let changes = calls.clone();
        let (mut window, control, _, _) = surface(
            &mut app,
            Segmented::new(vec![
                SegmentedOption::new("First alias", "same"),
                SegmentedOption::new("Other", "other"),
                SegmentedOption::new("Second alias", "same"),
            ])
            .on_change(move |value, _, _| changes.borrow_mut().push(value)),
        );
        press(&mut window, "tab");
        let first = focused(&mut window);
        press(&mut window, "end");
        let second = focused(&mut window);
        assert_ne!(first, second);
        assert!(calls.borrow().is_empty());
        window.update(|window, cx| {
            control.update(cx, |control, cx| {
                control.set_options(vec![
                    SegmentedOption::new("第一个", "same"),
                    SegmentedOption::new("第二个", "same"),
                    SegmentedOption::new("其他", "other"),
                ]);
                cx.notify();
            });
            window.draw(cx);
        });
        assert_eq!(
            focused(&mut window),
            second,
            "the second occurrence must keep its own focus"
        );
        assert!(window.debug_bounds("segmented-option-1-true").is_some());
        assert!(window.debug_bounds("segmented-option-2-false").is_some());
        assert!(calls.borrow().is_empty());
        press(&mut window, "right");
        assert_ne!(
            focused(&mut window),
            second,
            "Right must now reach Other at its new position"
        );
        assert_eq!(calls.borrow().as_slice(), &[SharedString::from("other")]);
        press(&mut window, "left");
        assert_eq!(focused(&mut window), second);
        assert_eq!(
            calls.borrow().as_slice(),
            &[SharedString::from("other"), SharedString::from("same")],
        );
        press(&mut window, "home");
        assert_eq!(focused(&mut window), first);
        assert_eq!(
            calls.borrow().len(),
            2,
            "moving between equal-valued choices is not a value change"
        );
    }

    #[test]
    fn retained_segmented_disabled_selection_is_not_an_interactive_tab_stop()
    -> Result<(), &'static str> {
        let mut app = gpui::TestAppContext::single();
        let calls = Rc::new(RefCell::new(Vec::<SharedString>::new()));
        let changes = calls.clone();
        let (mut window, _, _, after) = surface(
            &mut app,
            Segmented::new(vec![
                SegmentedOption::new("Disabled selected", "disabled").disabled(true),
                SegmentedOption::new("Available", "available"),
            ])
            .value("disabled")
            .on_change(move |value, _, _| changes.borrow_mut().push(value)),
        );
        assert!(window.debug_bounds("segmented-option-0-true").is_some());
        press(&mut window, "tab");
        assert_ne!(focused(&mut window), after);
        assert!(
            calls.borrow().is_empty(),
            "focus entry must not change the selected value"
        );
        assert!(window.debug_bounds("segmented-option-0-true").is_some());
        press(&mut window, "space");
        assert_eq!(
            calls.borrow().as_slice(),
            &[SharedString::from("available")]
        );
        assert!(window.debug_bounds("segmented-option-0-false").is_some());
        assert!(window.debug_bounds("segmented-option-1-true").is_some());
        let disabled = window
            .debug_bounds("segmented-option-0-false")
            .ok_or("disabled selected option bounds are missing before click")?;
        window.simulate_click(disabled.center(), Modifiers::none());
        window.update(|window, cx| window.draw(cx));
        assert_eq!(calls.borrow().len(), 1);
        press(&mut window, "tab");
        assert_eq!(focused(&mut window), after);
        Ok(())
    }

    #[test]
    fn retained_segmented_empty_and_all_disabled_groups_do_not_capture_tab() {
        for options in [
            vec![],
            vec![
                SegmentedOption::new("First", "first").disabled(true),
                SegmentedOption::new("Second", "second").disabled(true),
            ],
        ] {
            let mut app = gpui::TestAppContext::single();
            let (mut window, _, before, after) = surface(&mut app, Segmented::new(options));
            press(&mut window, "tab");
            assert_eq!(focused(&mut window), after);
            press(&mut window, "shift-tab");
            assert_eq!(focused(&mut window), before);
        }
    }
}
