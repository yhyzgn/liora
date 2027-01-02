//! Smooth exponential-decay caret gliding for [`super::MarkdownEditor`].
//!
//! Instead of snapping abruptly between offsets, the caret glides toward its
//! target position with a short exponential time constant (`30 ms`), settling
//! quickly enough that rapid typing never outruns it while giving arrow-key
//! and pointer navigation a fluid, desktop-native feel.

use gpui::{Pixels, Point, point, px};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

/// Exponential decay time constant in seconds (`30 ms` settles >90% in ~70 ms).
const GLIDE_TAU_SECS: f32 = 0.03;

/// Distance threshold in logical pixels below which the caret snaps to rest.
const SNAP_THRESHOLD_PX: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct CaretPlace {
    pub block_id: u64,
    pub offset: usize,
}

#[derive(Clone, Copy)]
struct CaretState {
    place: CaretPlace,
    drawn: Point<Pixels>,
    remaining: Point<Pixels>,
    timestamp: Instant,
}

/// Shared per-editor smooth caret state updated during paint passes.
///
/// Tracks the remaining delta from the logical target so scrolling the document
/// carries a resting caret along without lagging behind the text.
#[derive(Clone, Default)]
pub(super) struct CaretGlide {
    state: Rc<Cell<Option<CaretState>>>,
    seen_this_frame: Rc<Cell<bool>>,
}

impl CaretGlide {
    /// Marks the start of a new frame.
    ///
    /// If no caret was painted during the previous frame (for example due to an
    /// active range selection or lost focus), gliding resets cleanly so the next
    /// caret starts directly at its target position.
    pub(super) fn begin_frame(&self) {
        if !self.seen_this_frame.replace(false) {
            self.state.set(None);
        }
    }

    /// Clears any in-flight glide state immediately.
    ///
    /// Called when switching modes or when smooth caret motion is disabled.
    pub(super) fn reset(&self) {
        self.state.set(None);
        self.seen_this_frame.set(false);
    }

    /// Advances the caret toward `target` for `place` at `now`.
    ///
    /// Returns the visual draw origin and whether another animation frame is
    /// needed to finish settling.
    pub(super) fn step(
        &self,
        place: CaretPlace,
        target: Point<Pixels>,
        now: Instant,
    ) -> (Point<Pixels>, bool) {
        self.seen_this_frame.set(true);
        let remaining = match self.state.get() {
            None => Point::default(),
            Some(prev) if prev.place != place => prev.drawn - target,
            Some(prev) => {
                let dt = now.saturating_duration_since(prev.timestamp).as_secs_f32();
                let decay = (-dt / GLIDE_TAU_SECS).exp();
                point(prev.remaining.x * decay, prev.remaining.y * decay)
            }
        };
        let remaining = if remaining.x.abs() < px(SNAP_THRESHOLD_PX)
            && remaining.y.abs() < px(SNAP_THRESHOLD_PX)
        {
            Point::default()
        } else {
            remaining
        };
        let drawn = target + remaining;
        self.state.set(Some(CaretState {
            place,
            drawn,
            remaining,
            timestamp: now,
        }));
        (drawn, remaining != Point::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn caret_glides_smoothly_and_settles_without_overshoot() {
        let glide = CaretGlide::default();
        let t0 = Instant::now();
        let p0 = CaretPlace {
            block_id: 1,
            offset: 0,
        };
        let p1 = CaretPlace {
            block_id: 1,
            offset: 8,
        };

        let (pos, animating) = glide.step(p0, point(px(10.0), px(20.0)), t0);
        assert_eq!(pos, point(px(10.0), px(20.0)));
        assert!(!animating);

        glide.begin_frame();
        let (pos, animating) = glide.step(
            p1,
            point(px(90.0), px(20.0)),
            t0 + Duration::from_millis(16),
        );
        assert_eq!(pos, point(px(10.0), px(20.0)));
        assert!(animating);

        glide.begin_frame();
        let (mid, animating) = glide.step(
            p1,
            point(px(90.0), px(20.0)),
            t0 + Duration::from_millis(46),
        );
        assert!(mid.x > px(10.0) && mid.x < px(90.0));
        assert!(animating);

        glide.begin_frame();
        let (done, animating) = glide.step(
            p1,
            point(px(90.0), px(20.0)),
            t0 + Duration::from_millis(400),
        );
        assert_eq!(done, point(px(90.0), px(20.0)));
        assert!(!animating);
    }
}
