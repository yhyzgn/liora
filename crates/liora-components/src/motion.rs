//! Motion module.
//!
//! This public module implements the Liora motion presets and animation helpers used across interactive components. It keeps the reusable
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

use gpui::{
    Animation, AnimationElement, AnimationExt, ElementId, IntoElement, SpringAnimation,
    SpringConfig, SpringTarget, Styled, radians,
};
use liora_icons::Icon;
use std::{f32::consts::TAU, time::Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control motion duration behavior.
pub enum MotionDuration {
    /// Uses the `Fast` option for `MotionDuration`.
    Fast,
    /// Uses the `Normal` option for `MotionDuration`.
    Normal,
    /// Uses the `Slow` option for `MotionDuration`.
    Slow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control motion easing behavior.
pub enum MotionEasing {
    /// Uses the `Linear` option for `MotionEasing`.
    Linear,
    /// Uses the `EaseInOut` option for `MotionEasing`.
    EaseInOut,
    /// Uses the `EaseOut` option for `MotionEasing`.
    EaseOut,
    /// Uses the `Elastic` option for `MotionEasing`.
    Elastic,
}

/// Physical spring presets for interruptible native GPUI motion.
///
/// Unlike duration-based easing, GPUI retains position and velocity when the
/// target changes under the same element ID. Existing motion helpers keep their
/// duration-based behavior; springs are opt-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionSpring {
    /// A critically damped spring for smooth motion without overshoot.
    Gentle,
    /// A faster critically damped spring for compact interactive controls.
    Snappy,
    /// An underdamped spring with a visible overshoot before settling.
    Bouncy,
}

impl MotionSpring {
    /// Returns the finite, positive physical parameters for this preset.
    pub fn config(self) -> SpringConfig {
        match self {
            Self::Gentle => SpringConfig::new(100.0, 20.0, 1.0),
            Self::Snappy => SpringConfig::new(400.0, 40.0, 1.0),
            Self::Bouncy => SpringConfig::new(200.0, 15.0, 1.0),
        }
    }

    /// Creates a stateful spring targeting a scalar, pixels, or another GPUI target.
    ///
    /// ```
    /// use gpui::{AnimationExt, px};
    /// use liora_components::{MotionSpring, Space, Text};
    ///
    /// let animated_row = Space::new()
    ///     .child(Text::new("Status"))
    ///     .with_spring(
    ///         "status-gap",
    ///         MotionSpring::Snappy.animation_to(px(24.0)).from(px(4.0)),
    ///         |row, gap| row.gap(gap),
    ///     );
    /// ```
    ///
    /// Apply it with `AnimationExt::with_spring` and reuse a stable element ID
    /// across renders. A newly mounted spring starts at the target; use `.from`
    /// for an entrance animation. Running springs respect `App::set_reduce_motion`.
    /// Avoid spring overshoot for values constrained to a range, such as opacity.
    pub fn animation_to<T: SpringTarget>(self, target: T) -> SpringAnimation<T> {
        SpringAnimation::new(self.config()).to(target)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control motion preset behavior.
pub enum MotionPreset {
    /// Uses the `FadeIn` option for `MotionPreset`.
    FadeIn,
    /// Uses the `FadeOut` option for `MotionPreset`.
    FadeOut,
    /// Uses the `PopIn` option for `MotionPreset`.
    PopIn,
    /// Uses the `Pulse` option for `MotionPreset`.
    Pulse,
    /// Uses the `Spin` option for `MotionPreset`.
    Spin,
    /// Uses the `ElasticSlide` option for `MotionPreset`.
    ElasticSlide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control motion curve behavior.
pub enum MotionCurve {
    /// Uses the `Linear` option for `MotionCurve`.
    Linear,
    /// Uses the `EaseInOut` option for `MotionCurve`.
    EaseInOut,
    /// Uses the `EaseOut` option for `MotionCurve`.
    EaseOut,
    /// Uses the `ElasticSnap` option for `MotionCurve`.
    ElasticSnap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control fade direction behavior.
pub enum FadeDirection {
    /// Uses the in direction.
    In,
    /// Uses the out direction.
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq)]
/// Fluent native GPUI component for rendering Liora interpolator.
pub struct Interpolator {
    from: f32,
    to: f32,
}

impl MotionDuration {
    /// Borrows this value as duration.
    pub fn as_duration(self) -> Duration {
        match self {
            Self::Fast => Duration::from_millis(220),
            Self::Normal => Duration::from_millis(320),
            Self::Slow => Duration::from_millis(900),
        }
    }
}

impl Interpolator {
    /// Creates `Interpolator` initialized from the supplied from, and to.
    pub fn new(from: f32, to: f32) -> Self {
        Self { from, to }
    }

    /// Performs the from operation used by this component.
    pub fn from(&self) -> f32 {
        self.from
    }

    /// Performs the to operation used by this component.
    pub fn to(&self) -> f32 {
        self.to
    }

    /// Performs the sample operation used by this component.
    pub fn sample(&self, delta: f32) -> f32 {
        self.sample_with(delta, MotionCurve::Linear)
    }

    /// Performs the sample with operation used by this component.
    pub fn sample_with(&self, delta: f32, curve: MotionCurve) -> f32 {
        self.from + (self.to - self.from) * curve_progress(delta, curve)
    }

    /// Performs the map operation used by this component.
    pub fn map(&self, delta: f32, mapper: impl FnOnce(f32) -> f32) -> f32 {
        self.from + (self.to - self.from) * mapper(delta.clamp(0.0, 1.0))
    }
}

/// Performs the motion animation operation used by this component.
pub fn motion_animation(duration: MotionDuration, easing: MotionEasing) -> Animation {
    Animation::new(duration.as_duration()).with_easing(move |delta| ease(delta, easing))
}

/// Performs the repeating motion animation operation used by this component.
pub fn repeating_motion_animation(duration: MotionDuration, easing: MotionEasing) -> Animation {
    motion_animation(duration, easing).repeat()
}

/// Performs the fade operation used by this component.
pub fn fade<E>(
    id: impl Into<ElementId>,
    direction: FadeDirection,
    element: E,
) -> AnimationElement<E>
where
    E: Styled + IntoElement + 'static,
{
    element.with_animation(
        ElementId::from(id.into()),
        motion_animation(MotionDuration::Fast, MotionEasing::EaseOut),
        move |element, delta| {
            let opacity = match direction {
                FadeDirection::In => delta,
                FadeDirection::Out => 1.0 - delta,
            };
            element.opacity(opacity)
        },
    )
}

/// Performs the fade in operation used by this component.
pub fn fade_in<E>(id: impl Into<ElementId>, element: E) -> AnimationElement<E>
where
    E: Styled + IntoElement + 'static,
{
    fade(id, FadeDirection::In, element)
}

/// Performs the fade out operation used by this component.
pub fn fade_out<E>(id: impl Into<ElementId>, element: E) -> AnimationElement<E>
where
    E: Styled + IntoElement + 'static,
{
    fade(id, FadeDirection::Out, element)
}

/// Performs the pop in operation used by this component.
pub fn pop_in<E>(id: impl Into<ElementId>, element: E) -> AnimationElement<E>
where
    E: Styled + IntoElement + 'static,
{
    element.with_animation(
        ElementId::from(id.into()),
        motion_animation(MotionDuration::Normal, MotionEasing::EaseOut),
        |element, delta| element.opacity(0.86 + delta * 0.14),
    )
}

/// Performs the pulse operation used by this component.
pub fn pulse<E>(id: impl Into<ElementId>, element: E) -> AnimationElement<E>
where
    E: Styled + IntoElement + 'static,
{
    element.with_animation(
        ElementId::from(id.into()),
        repeating_motion_animation(MotionDuration::Slow, MotionEasing::EaseInOut),
        |element, delta| element.opacity(0.62 + pulse_alpha(delta) * 0.38),
    )
}

/// Performs the spin icon operation used by this component.
pub fn spin_icon(id: impl Into<ElementId>, icon: Icon) -> AnimationElement<Icon> {
    spin_icon_with_duration(id, icon, MotionDuration::Slow.as_duration())
}

/// Performs the spin icon operation with an explicit cycle duration.
pub fn spin_icon_with_duration(
    id: impl Into<ElementId>,
    icon: Icon,
    cycle_duration: Duration,
) -> AnimationElement<Icon> {
    icon.with_animation(
        ElementId::from(id.into()),
        Animation::new(cycle_duration.max(Duration::from_millis(100)))
            .repeat_synced()
            .with_easing(|delta| delta),
        move |icon, delta| {
            let turn = delta.fract();
            icon.rotation(radians(turn * TAU))
        },
    )
}

/// Performs the elastic slide operation used by this component.
pub fn elastic_slide(delta: f32) -> f32 {
    let t = delta.clamp(0.0, 1.0);
    let c1 = 1.35;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Performs the elastic snap operation used by this component.
pub fn elastic_snap(delta: f32) -> f32 {
    let eased = gpui::ease_in_out(delta.clamp(0.0, 1.0));
    let snap_start = 0.62;

    if eased <= snap_start {
        eased
    } else {
        let local = (eased - snap_start) / (1.0 - snap_start);
        snap_start + (1.0 - snap_start) * elastic_slide(local)
    }
}

/// Performs the slide snap operation used by this component.
pub fn slide_snap(from: f32, to: f32, delta: f32) -> f32 {
    Interpolator::new(from, to).sample_with(delta, MotionCurve::ElasticSnap)
}

fn curve_progress(delta: f32, curve: MotionCurve) -> f32 {
    match curve {
        MotionCurve::Linear => gpui::linear(delta.clamp(0.0, 1.0)),
        MotionCurve::EaseInOut => gpui::ease_in_out(delta.clamp(0.0, 1.0)),
        MotionCurve::EaseOut => gpui::ease_out_quint()(delta.clamp(0.0, 1.0)),
        MotionCurve::ElasticSnap => elastic_snap(delta),
    }
}

fn ease(delta: f32, easing: MotionEasing) -> f32 {
    match easing {
        MotionEasing::Linear => gpui::linear(delta),
        MotionEasing::EaseInOut => gpui::ease_in_out(delta),
        MotionEasing::EaseOut => gpui::ease_out_quint()(delta),
        MotionEasing::Elastic => elastic_slide(delta).clamp(0.0, 1.0),
    }
}

fn pulse_alpha(delta: f32) -> f32 {
    gpui::pulsating_between(0.0, 1.0)(delta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        Context, Render, SpringState, TestAppContext, Window, WindowHandle, div, px, rgb, size,
    };
    use std::error::Error;

    // Explicit draws measure value policy, not native scheduling or retirement
    fn draw<V: Render + 'static>(
        window: &WindowHandle<V>,
        cx: &mut TestAppContext,
    ) -> Result<(), Box<dyn Error>> {
        let window: gpui::AnyWindowHandle = (*window).into();
        window.update(cx, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })?;
        Ok(())
    }

    struct PopInConsumer;

    impl Render for PopInConsumer {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            pop_in("pop-in-consumer", div().size(px(20.0)).bg(rgb(0xff0000)))
        }
    }

    fn painted_opacity(
        window: &WindowHandle<PopInConsumer>,
        cx: &mut TestAppContext,
    ) -> Result<f32, Box<dyn Error>> {
        draw(window, cx)?;
        window
            .update(cx, |_, window, _| {
                let quads = window.painted_quads();
                assert_eq!(quads.len(), 1, "the consumer must paint one visible quad");
                quads[0].background.as_solid().map(|color| color.a)
            })?
            .ok_or_else(|| "consumer background was not solid".into())
    }

    #[gpui::test]
    fn pop_in_paints_initial_intermediate_and_final_opacity(cx: &mut TestAppContext) {
        let result = (|| -> Result<(), Box<dyn Error>> {
            cx.update(|cx| cx.set_reduce_motion(false));
            let window = cx.open_window(size(px(100.0), px(100.0)), |_, _| PopInConsumer);
            cx.run_until_parked();
            let initial = painted_opacity(&window, cx)?;
            assert!((initial - 0.86).abs() < 0.000_01);

            cx.executor().advance_clock(Duration::from_millis(80));
            let intermediate = painted_opacity(&window, cx)?;
            assert!(intermediate > initial && intermediate < 1.0);

            cx.executor().advance_clock(Duration::from_millis(240));
            assert_eq!(painted_opacity(&window, cx)?, 1.0);
            cx.executor().advance_clock(Duration::from_secs(1));
            assert_eq!(painted_opacity(&window, cx)?, 1.0);
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn pop_in_reduced_motion_finishes_active_and_new_consumers(cx: &mut TestAppContext) {
        let result = (|| -> Result<(), Box<dyn Error>> {
            cx.update(|cx| cx.set_reduce_motion(false));
            let window = cx.open_window(size(px(100.0), px(100.0)), |_, _| PopInConsumer);
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(80));
            let moving = painted_opacity(&window, cx)?;
            assert!(moving > 0.86 && moving < 1.0);

            cx.update(|cx| cx.set_reduce_motion(true));
            assert_eq!(painted_opacity(&window, cx)?, 1.0);
            let reduced_window = cx.open_window(size(px(100.0), px(100.0)), |_, _| PopInConsumer);
            cx.run_until_parked();
            assert_eq!(painted_opacity(&reduced_window, cx)?, 1.0);
            cx.executor().advance_clock(Duration::from_millis(80));
            assert_eq!(painted_opacity(&window, cx)?, 1.0);
            assert_eq!(painted_opacity(&reduced_window, cx)?, 1.0);
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[gpui::test]
    fn spring_consumer_observes_app_reduced_motion_policy(cx: &mut gpui::TestAppContext) {
        let result = (|| -> Result<(), Box<dyn Error>> {
            use gpui::Pixels;
            use std::{cell::RefCell, rc::Rc};

            fn last_value(values: &RefCell<Vec<Pixels>>) -> Result<Pixels, Box<dyn Error>> {
                values
                    .borrow()
                    .last()
                    .copied()
                    .ok_or_else(|| "spring consumer was not rendered".into())
            }

            struct Consumer {
                target: Pixels,
                values: Rc<RefCell<Vec<Pixels>>>,
            }

            impl Render for Consumer {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    let values = self.values.clone();
                    div().with_spring(
                        "motion-policy-consumer",
                        MotionSpring::Snappy.animation_to(self.target).from(px(0.0)),
                        move |row, value| {
                            values.borrow_mut().push(value);
                            row.left(value)
                        },
                    )
                }
            }

            cx.update(|cx| cx.set_reduce_motion(false));
            let values = Rc::new(RefCell::new(Vec::new()));
            let window = cx.open_window(size(px(100.0), px(100.0)), {
                let values = values.clone();
                move |_, _| Consumer {
                    target: px(100.0),
                    values,
                }
            });
            cx.run_until_parked();
            let normal_initial = values.borrow()[0];
            assert_eq!(normal_initial, px(0.0));

            cx.executor().advance_clock(Duration::from_millis(50));
            draw(&window, cx)?;
            let moving = last_value(&values)?;
            assert!(moving > px(0.0) && moving < px(100.0));

            cx.update(|cx| cx.set_reduce_motion(true));
            draw(&window, cx)?;
            assert_eq!(last_value(&values)?, px(100.0));
            assert_ne!(normal_initial, last_value(&values)?);

            let reduced_values = Rc::new(RefCell::new(Vec::new()));
            let reduced_window = cx.open_window(size(px(100.0), px(100.0)), {
                let values = reduced_values.clone();
                move |_, _| Consumer {
                    target: px(100.0),
                    values,
                }
            });
            cx.run_until_parked();
            assert_eq!(reduced_values.borrow()[0], px(100.0));
            assert_ne!(normal_initial, reduced_values.borrow()[0]);

            cx.update(|cx| cx.set_reduce_motion(false));
            cx.executor().advance_clock(Duration::from_millis(50));
            draw(&window, cx)?;
            draw(&reduced_window, cx)?;
            assert_eq!(last_value(&values)?, px(100.0));
            assert_eq!(last_value(&reduced_values)?, px(100.0));

            window.update(cx, |view, _, cx| {
                view.target = px(0.0);
                cx.notify();
            })?;
            cx.run_until_parked();
            assert_eq!(last_value(&values)?, px(100.0));
            cx.executor().advance_clock(Duration::from_millis(50));
            draw(&window, cx)?;
            let retargeted = last_value(&values)?;
            assert!(retargeted > px(0.0) && retargeted < px(100.0));

            window.update(cx, |view, _, cx| {
                view.target = px(100.0);
                cx.notify();
            })?;
            cx.run_until_parked();
            let immediate = last_value(&values)?;
            assert!(
                immediate > retargeted - px(0.000_1) && immediate < retargeted + px(0.000_1),
                "in-flight retargeting must preserve the current position"
            );
            cx.executor().advance_clock(Duration::from_millis(1));
            draw(&window, cx)?;
            assert!(
                last_value(&values)? < retargeted,
                "in-flight velocity must continue briefly away from the new target"
            );
            cx.executor().advance_clock(Duration::from_secs(1));
            draw(&window, cx)?;
            assert_eq!(last_value(&values)?, px(100.0));
            Ok(())
        })();
        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn spring_presets_are_valid_and_settle_in_finite_time() {
        for preset in [
            MotionSpring::Gentle,
            MotionSpring::Snappy,
            MotionSpring::Bouncy,
        ] {
            let config = preset.config();
            let initial = SpringState::default();
            let duration = config.settle_time(initial, 1.0, 0.001);
            assert!(duration > Duration::ZERO && duration < Duration::from_secs(3));
            let settled = config.step(initial, 1.0, duration.as_secs_f32());
            assert!(config.is_settled(settled, 1.0, 0.001));
            let _animation = preset.animation_to(gpui::px(24.0)).from(gpui::px(0.0));
        }
    }

    #[test]
    fn spring_step_is_independent_of_frame_partitioning() {
        for preset in [
            MotionSpring::Gentle,
            MotionSpring::Snappy,
            MotionSpring::Bouncy,
        ] {
            let config = preset.config();
            let initial = SpringState {
                position: 0.0,
                velocity: 2.0,
            };
            let whole = config.step(initial, 1.0, 0.2);
            let split = config.step(config.step(initial, 1.0, 0.1), 1.0, 0.1);
            assert!((whole.position - split.position).abs() < 0.0001);
            assert!((whole.velocity - split.velocity).abs() < 0.0001);
        }
    }

    #[test]
    fn spring_presets_have_intentional_damping_and_retarget_continuity() {
        assert_eq!(MotionSpring::Gentle.config().canonical().1, 1.0);
        assert_eq!(MotionSpring::Snappy.config().canonical().1, 1.0);
        let config = MotionSpring::Bouncy.config();
        assert!(config.canonical().1 < 1.0);
        assert!(config.step(SpringState::default(), 1.0, 0.25).position > 1.0);
        let moving = config.step(SpringState::default(), 1.0, 0.1);
        let retargeted = config.step(moving, -1.0, 0.0);
        assert!((moving.position - retargeted.position).abs() < 0.0001);
        assert!((moving.velocity - retargeted.velocity).abs() < 0.0001);
    }

    #[test]
    fn motion_duration_tokens_track_liora_defaults() {
        assert_eq!(
            MotionDuration::Fast.as_duration(),
            Duration::from_millis(220)
        );
        assert_eq!(
            MotionDuration::Normal.as_duration(),
            Duration::from_millis(320)
        );
        assert_eq!(
            MotionDuration::Slow.as_duration(),
            Duration::from_millis(900)
        );
    }

    #[test]
    fn elastic_slide_overshoots_then_settles() {
        assert!(elastic_slide(0.0).abs() < 0.000_01);
        assert_eq!(elastic_slide(1.0), 1.0);
        assert!(elastic_slide(0.7) > 1.0);
    }

    #[test]
    fn interpolator_samples_common_curves() {
        let interpolator = Interpolator::new(10.0, 20.0);

        assert_eq!(interpolator.from(), 10.0);
        assert_eq!(interpolator.to(), 20.0);
        assert_eq!(interpolator.sample(0.5), 15.0);
        assert!(interpolator.sample_with(0.25, MotionCurve::EaseInOut) < 12.5);
        assert_eq!(interpolator.map(0.5, |delta| delta * delta), 12.5);
    }

    #[test]
    fn elastic_snap_accelerates_decelerates_and_snaps() {
        assert!(elastic_snap(0.25) < 0.25);
        assert!((elastic_snap(1.0) - 1.0).abs() < 0.000_01);
        assert!(elastic_snap(0.75) > 1.0);
    }

    #[test]
    fn slide_snap_overshoots_toward_target() {
        assert!(slide_snap(3.0, 21.0, 0.25) < 3.0 + (21.0 - 3.0) * 0.25);
        assert!(slide_snap(3.0, 21.0, 0.75) > 21.0);
        assert!(slide_snap(21.0, 3.0, 0.75) < 3.0);
        assert_eq!(slide_snap(3.0, 21.0, 1.0), 21.0);
    }

    #[test]
    fn elastic_easing_is_bounded_for_gpui_animation() {
        let animation = motion_animation(MotionDuration::Normal, MotionEasing::Elastic);
        let eased = (animation.easing)(0.7);

        assert!((0.0..=1.0).contains(&eased));
    }

    #[test]
    fn slow_motion_duration_is_nine_hundred_milliseconds() {
        assert_eq!(
            MotionDuration::Slow.as_duration(),
            Duration::from_millis(900)
        );
    }
}
