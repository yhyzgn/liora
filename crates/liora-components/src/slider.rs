//! Native numeric range input with min-origin snapping and endpoint access
//!
//! Retain the Slider entity in the parent view to preserve focus and dragging
//! Keyboard and pointer updates share the same normalized value and callback
//! Theme and accessible names resolve through the current application Config

use std::rc::Rc;

use gpui::{
    App, Bounds, Context, Element, ElementId, Entity, FocusHandle, Focusable, GlobalElementId,
    InspectorElementId, LayoutId, MouseButton, MouseMoveEvent, Pixels, Point, Render, Style,
    Window, fill, point, prelude::*, px, relative, size,
};
use liora_core::{Config, LocalizedText};

// Share the registered handler only when a new value needs to leave the entity update.
type ChangeHandler = Rc<dyn Fn(f64, &mut Window, &mut App)>;
type Change = (f64, ChangeHandler);

// Keep horizontal travel inside the hit area, including at both endpoints.
const HIT_HEIGHT: f32 = 24.0;
const THUMB_SIZE: f32 = 16.0;
const TRACK_HEIGHT: f32 = 6.0;

/// Native GPUI control for selecting a value within a numeric range.
/// Retain the entity across renders to preserve its value and interaction state.
pub struct Slider {
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    disabled: bool,
    aria_label: Option<LocalizedText>,
    focus_handle: FocusHandle,
    is_dragging: bool,
    last_bounds: Option<Bounds<Pixels>>,
    on_change: Option<ChangeHandler>,
}

impl Slider {
    /// Creates `Slider` initialized from the supplied value
    pub fn new(value: f64, cx: &mut Context<Self>) -> Self {
        Self {
            value: if value.is_finite() { value } else { 0.0 },
            min: 0.0,
            max: 100.0,
            step: 1.0,
            disabled: false,
            aria_label: None,
            focus_handle: cx.focus_handle().tab_stop(true),
            is_dragging: false,
            last_bounds: None,
            on_change: None,
        }
    }

    /// Sets the lower numeric boundary
    pub fn min(mut self, min: f64) -> Self {
        if min.is_finite() {
            self.min = min;
        }
        self
    }
    /// Sets the upper numeric boundary
    pub fn max(mut self, max: f64) -> Self {
        if max.is_finite() {
            self.max = max;
        }
        self
    }
    /// Sets the increment used by numeric or time controls
    pub fn step(mut self, step: f64) -> Self {
        if step.is_finite() && step > 0.0 {
            self.step = step;
        }
        self
    }
    /// Toggles the disabled state and suppresses user interaction when enabled
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self.focus_handle = self.focus_handle.tab_stop(!d);
        self
    }

    /// Sets the accessible name resolved using the current locale
    pub fn aria_label(mut self, label: impl Into<LocalizedText>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Runs after a distinct user value is stored and the entity update ends.
    /// The callback can read or update the original Slider entity synchronously.
    pub fn on_change(mut self, cb: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(cb));
        self
    }

    fn normalized_value(&self, value: f64) -> f64 {
        let min = self.min.min(self.max);
        let max = self.min.max(self.max);
        if value.is_nan() || value <= min {
            return min;
        }
        if value >= max {
            return max;
        }
        let distance = value - min;
        let steps = distance / self.step;
        if distance.is_finite() && steps.is_finite() {
            let snapped = (min + steps.round() * self.step).clamp(min, max);
            // A grid product one ULP below the endpoint is the same terminal step
            return if self.step > (max - max.next_down()) * 2.0
                && snapped > min
                && snapped >= max.next_down()
            {
                max
            } else {
                snapped
            };
        }
        // Remainders retain the min-origin grid without overflowing distance or step count
        let remainder =
            (value.rem_euclid(self.step) - min.rem_euclid(self.step)).rem_euclid(self.step);
        if remainder == 0.0 {
            value
        } else if remainder < self.step - remainder {
            (value - remainder).clamp(min, max)
        } else {
            (value + (self.step - remainder)).clamp(min, max)
        }
    }

    fn range_fraction(value: f64, min: f64, max: f64) -> f64 {
        if min == max {
            return 0.0;
        }
        let span = max - min;
        if span.is_finite() {
            ((value - min) / span).clamp(0.0, 1.0)
        } else {
            ((value / 2.0 - min / 2.0) / (max / 2.0 - min / 2.0)).clamp(0.0, 1.0)
        }
    }

    /// Returns the current stored value for host rendering or persistence.
    /// The initial value is normalized on the first render; user changes are normalized immediately.
    pub fn value(&self) -> f64 {
        self.value
    }

    fn commit_value(&mut self, value: f64, cx: &mut Context<Self>) -> Option<Change> {
        let value = self.normalized_value(value);
        if value == self.value {
            return None;
        }
        self.value = value;
        cx.notify();
        self.on_change.clone().map(|callback| (value, callback))
    }

    fn dispatch(change: Option<Change>, window: &mut Window, cx: &mut App) {
        // Hosts receive a fully committed interaction after GPUI returns the entity lease.
        if let Some((value, callback)) = change {
            callback(value, window, cx);
        }
    }

    fn previous_value(&self) -> f64 {
        let min = self.min.min(self.max);
        let max = self.min.max(self.max);
        if self.value != max {
            return self.value - self.step;
        }
        let distance = max - min;
        let remainder = if distance.is_finite() {
            distance.rem_euclid(self.step)
        } else {
            (max.rem_euclid(self.step) - min.rem_euclid(self.step)).rem_euclid(self.step)
        };
        let candidate = max - remainder;
        let rounded_endpoint =
            self.step > (max - max.next_down()) * 2.0 && candidate >= max.next_down();
        if remainder > 0.0 && !rounded_endpoint {
            candidate
        } else {
            max - self.step
        }
    }

    fn handle_key_down(
        &mut self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Change> {
        if self.disabled {
            return None;
        }
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if key == "tab" {
            if !modifiers.control && !modifiers.alt && !modifiers.platform && !modifiers.function {
                if modifiers.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
                cx.stop_propagation();
            }
            return None;
        }
        if modifiers.modified() {
            return None;
        }
        let value = match key {
            "left" | "down" => self.previous_value(),
            "right" | "up" => self.value + self.step,
            "home" => self.min.min(self.max),
            "end" => self.min.max(self.max),
            _ => return None,
        };
        cx.stop_propagation();
        self.commit_value(value, cx)
    }

    fn handle_mouse_down(
        &mut self,
        event: &gpui::MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Change> {
        if self.disabled {
            return None;
        }
        window.focus(&self.focus_handle, cx);
        self.is_dragging = true;
        self.update_value_from_mouse(event.position, cx)
    }

    fn handle_mouse_up(
        &mut self,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> Option<Change> {
        // Clear the drag before the host sees the release's final value.
        if !std::mem::take(&mut self.is_dragging) || self.disabled {
            return None;
        }
        self.update_value_from_mouse(position, cx)
    }

    fn handle_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) -> Option<Change> {
        if !event.dragging() {
            self.is_dragging = false;
            return None;
        }
        if !self.is_dragging || self.disabled {
            return None;
        }
        self.update_value_from_mouse(event.position, cx)
    }

    fn track_span(bounds: Bounds<Pixels>) -> (Pixels, Pixels) {
        // Clamp the inset when the available width is smaller than a full thumb.
        let inset = px(THUMB_SIZE).min(bounds.size.width) / 2.0;
        (bounds.left() + inset, bounds.size.width - inset * 2.0)
    }

    fn update_value_from_mouse(
        &mut self,
        pos: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> Option<Change> {
        let bounds = self.last_bounds?;
        let (left, width) = Self::track_span(bounds);
        // A container with no travel still supports keys, without division by zero on click.
        if width <= px(0.0) {
            return None;
        }
        let percentage = ((pos.x - left) / width).clamp(0.0, 1.0);
        let min = self.min.min(self.max);
        let max = self.min.max(self.max);
        let val = min * (1.0 - percentage as f64) + max * percentage as f64;
        self.commit_value(val, cx)
    }
}

impl Focusable for Slider {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

struct SliderElement {
    slider: Entity<Slider>,
}

impl Element for SliderElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = px(HIT_HEIGHT).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _window: &mut Window,
        cx: &mut App,
    ) -> () {
        self.slider.update(cx, |this, _| {
            this.last_bounds = Some(bounds);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // A fresh press supersedes a lost release before the target claims the drag in bubble.
        let previous_slider = self.slider.clone();
        window.on_mouse_event(move |event: &gpui::MouseDownEvent, phase, _, cx| {
            if phase == gpui::DispatchPhase::Capture
                && event.button == MouseButton::Left
                && previous_slider.read(cx).is_dragging
            {
                previous_slider.update(cx, |slider, _| slider.is_dragging = false);
            }
        });
        let dragging_slider = self.slider.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == gpui::DispatchPhase::Capture && dragging_slider.read(cx).is_dragging {
                let change =
                    dragging_slider.update(cx, |slider, cx| slider.handle_mouse_move(event, cx));
                Slider::dispatch(change, window, cx);
            }
        });
        let released_slider = self.slider.clone();
        window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, window, cx| {
            if phase == gpui::DispatchPhase::Capture
                && event.button == MouseButton::Left
                && released_slider.read(cx).is_dragging
            {
                let change = released_slider
                    .update(cx, |slider, cx| slider.handle_mouse_up(event.position, cx));
                Slider::dispatch(change, window, cx);
            }
        });
        let slider = self.slider.read(cx);
        let theme = &cx.global::<Config>().theme;
        let min = slider.min.min(slider.max);
        let max = slider.min.max(slider.max);
        let percentage = Slider::range_fraction(slider.value, min, max);

        let (left, width) = Slider::track_span(bounds);
        let track_height = px(TRACK_HEIGHT);
        let thumb_width = px(THUMB_SIZE).min(bounds.size.width);
        let thumb_height = px(THUMB_SIZE);
        let travelled = width * percentage as f32;

        let track_bg = theme.neutral.hover;
        let active_bg = if slider.disabled {
            theme.neutral.border
        } else {
            theme.primary.base
        };
        let thumb_bg = if slider.disabled {
            theme.neutral.text_disabled
        } else {
            theme.primary.base
        };

        // The thumb center, active fill and pointer mapping share the same travel span.
        let track_bounds = Bounds::new(
            point(left, bounds.center().y - track_height / 2.0),
            size(width, track_height),
        );
        if width > px(0.0) {
            window.paint_quad(fill(track_bounds, track_bg).corner_radii(track_height / 2.0));
        }
        if travelled > px(0.0) {
            let active_bounds = Bounds::new(track_bounds.origin, size(travelled, track_height));
            window.paint_quad(
                fill(active_bounds, active_bg).corner_radii(track_height.min(travelled) / 2.0),
            );
        }
        if thumb_width > px(0.0) {
            let thumb_bounds = Bounds::new(
                point(
                    left + travelled - thumb_width / 2.0,
                    bounds.center().y - thumb_height / 2.0,
                ),
                size(thumb_width, thumb_height),
            );
            window.paint_quad(fill(thumb_bounds, thumb_bg).corner_radii(thumb_width / 2.0));
        }
    }
}

impl Render for Slider {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.value = self.normalized_value(self.value);
        let fh = self.focus_handle.clone();

        let name = self.aria_label.as_ref().map(|label| label.resolve(cx));
        let focus_color = cx.global::<Config>().theme.primary.base;
        let disabled = self.disabled;
        let focus_handle = fh.clone();
        let focus_ring = gpui::canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                if !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard()
                {
                    window.paint_quad(
                        gpui::outline(bounds, focus_color, gpui::BorderStyle::default())
                            .border_widths(px(2.0))
                            .corner_radii(px(6.0)),
                    );
                }
            },
        )
        .absolute()
        .inset(-px(2.0));
        gpui::div()
            .id(("liora-slider", cx.entity().entity_id()))
            .role(gpui::Role::Slider)
            .when_some(name, |element, name| element.aria_label(name))
            .aria_numeric_value(self.value)
            .aria_numeric_value_step(self.step)
            .aria_min_numeric_value(self.min.min(self.max))
            .aria_max_numeric_value(self.min.max(self.max))
            .aria_orientation(gpui::accesskit::Orientation::Horizontal)
            .when(self.disabled, |element| {
                element.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
            })
            .relative()
            .w_full()
            .h(px(HIT_HEIGHT))
            .when(!self.disabled, |element| element.track_focus(&fh))
            .on_key_down({
                let owner = cx.weak_entity();
                move |event, window, cx| {
                    if let Ok(change) =
                        owner.update(cx, |slider, cx| slider.handle_key_down(event, window, cx))
                    {
                        Self::dispatch(change, window, cx);
                    }
                }
            })
            .when(!self.disabled, |s| s.cursor_pointer())
            .when(self.disabled, |s| s.cursor_not_allowed())
            .on_mouse_down(MouseButton::Left, {
                let owner = cx.weak_entity();
                move |event, window, cx| {
                    if let Ok(change) =
                        owner.update(cx, |slider, cx| slider.handle_mouse_down(event, window, cx))
                    {
                        Self::dispatch(change, window, cx);
                    }
                }
            })
            .child(SliderElement {
                slider: cx.entity().clone(),
            })
            .child(focus_ring)
    }
}

#[cfg(test)]
#[path = "slider/interaction_tests.rs"]
mod interaction_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[test]
    fn snapping_uses_range_origin_and_keeps_endpoints_reachable() {
        let mut app = TestAppContext::single();
        let slider = app.new(|cx| Slider::new(3.0, cx).min(3.0).max(10.0).step(4.0));
        app.update(|cx| {
            let slider = slider.read(cx);
            assert_eq!(slider.normalized_value(3.0), 3.0);
            assert_eq!(slider.normalized_value(6.0), 7.0);
            assert_eq!(slider.normalized_value(9.5), 10.0);
            assert_eq!(slider.normalized_value(10.0), 10.0);
            assert_eq!(slider.normalized_value(-100.0), 3.0);
        });
    }

    #[test]
    fn extreme_finite_ranges_keep_midpoint_and_values_in_range() {
        let mut app = TestAppContext::single();
        let slider = app.new(|cx| Slider::new(0.0, cx).min(-f64::MAX).max(f64::MAX));
        app.update(|cx| {
            let slider = slider.read(cx);
            assert_eq!(slider.normalized_value(0.0), 0.0);
            assert_eq!(Slider::range_fraction(0.0, -f64::MAX, f64::MAX), 0.5);
            assert_eq!(slider.normalized_value(1e308), 1e308);
            assert!(
                (Slider::range_fraction(1e308, -f64::MAX, f64::MAX) - 0.7781342323134002).abs()
                    < 1e-15
            );
            assert_eq!(slider.normalized_value(0.0), 0.0);
        });
    }

    #[test]
    fn overflowing_step_ratio_and_reversed_huge_range_remain_finite() {
        let mut app = TestAppContext::single();
        for step in [1.0, f64::from_bits(1)] {
            let slider = app.new(|cx| Slider::new(0.0, cx).min(f64::MAX).max(-f64::MAX).step(step));
            app.update(|cx| {
                let slider = slider.read(cx);
                assert_eq!(slider.normalized_value(0.0), 0.0);
                assert_eq!(slider.normalized_value(1e308), 1e308);
                assert_eq!(slider.normalized_value(f64::MAX), f64::MAX);
                assert_eq!(slider.normalized_value(-f64::MAX), -f64::MAX);
            });
        }
    }

    #[test]
    fn subnormal_step_rounds_to_nearest_when_step_count_overflows() {
        let mut app = TestAppContext::single();
        let unit = f64::from_bits(1);
        let slider = app.new(|cx| Slider::new(0.0, cx).min(-1.0).max(1.0).step(unit * 3.0));
        app.update(|cx| {
            let slider = slider.read(cx);
            let origin = (-1.0_f64).rem_euclid(unit * 3.0);
            for bits in 0..9 {
                let value = f64::from_bits(bits);
                let remainder = (value.rem_euclid(unit * 3.0) - origin).rem_euclid(unit * 3.0);
                let expected = if remainder <= unit {
                    value - remainder
                } else {
                    value + (unit * 3.0 - remainder)
                };
                assert_eq!(slider.normalized_value(value), expected);
            }
        });
    }

    #[test]
    fn tiny_value_change_emits_once_and_repeated_value_is_noop()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::{cell::RefCell, rc::Rc};
        let mut app = TestAppContext::single();
        app.update(crate::init_liora);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let recorded = changes.clone();
        let slider = app.new(|cx| {
            Slider::new(0.0, cx)
                .step(f64::from_bits(1))
                .on_change(move |value, _, _| recorded.borrow_mut().push(value))
        });
        struct Surface(Entity<Slider>);
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                gpui::div().w_full().child(self.0.clone())
            }
        }
        let handle = app.open_window(size(px(400.), px(100.)), |_, _| Surface(slider.clone()));
        app.update_window(handle.into(), |_, window, cx| {
            // A repeated subnormal value must only dispatch its first committed change.
            for _ in 0..2 {
                let change =
                    slider.update(cx, |slider, cx| slider.commit_value(f64::from_bits(1), cx));
                Slider::dispatch(change, window, cx);
            }
            assert_eq!(slider.read(cx).value, f64::from_bits(1));
        })?;
        assert_eq!(*changes.borrow(), vec![f64::from_bits(1)]);
        app.quit();
        Ok(())
    }

    #[test]
    fn invalid_configuration_has_finite_bounded_values() {
        let mut app = TestAppContext::single();
        for step in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let slider = app.new(|cx| Slider::new(f64::NAN, cx).min(10.0).max(3.0).step(step));
            app.update(|cx| {
                let slider = slider.read(cx);
                for value in [f64::NAN, f64::INFINITY, -10.0, 5.0, 100.0] {
                    let value = slider.normalized_value(value);
                    assert!(value.is_finite() && (3.0..=10.0).contains(&value));
                }
            });
        }
    }
}
