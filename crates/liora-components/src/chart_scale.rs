//! Chart Scale module.
//!
//! This public module implements the Liora chart scale helpers for linear, point, and band coordinate mapping. It keeps the reusable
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

use gpui::SharedString;

// Invalid endpoints have no meaningful pixel location. Fall back to the origin
// so that even direct users of the scale helpers receive finite coordinates.
fn pixel_range(range: (f32, f32)) -> (f32, f32) {
    let finite = |x: f32| if x.is_finite() { x } else { 0.0 };
    (finite(range.0), finite(range.1))
}

// Extrapolation and signed band widths may exceed the f32 pixel range.
fn pixel(value: f64) -> f32 {
    value.clamp(-f64::from(f32::MAX), f64::from(f32::MAX)) as f32
}

#[derive(Clone, Copy, Debug, PartialEq)]
/// Fluent native GPUI component for rendering Liora scale linear.
pub struct ScaleLinear {
    domain: (f64, f64),
    range: (f32, f32),
}

impl ScaleLinear {
    /// Creates `ScaleLinear` initialized from the supplied domain, and range.
    pub fn new(domain: (f64, f64), range: (f32, f32)) -> Self {
        Self {
            domain,
            range: pixel_range(range),
        }
    }

    /// Maps a numeric scale value into the configured pixel range.
    pub fn tick(&self, value: f64) -> f32 {
        let (start, end) = self.domain;
        if !value.is_finite()
            || !start.is_finite()
            || !end.is_finite()
            || start == end
            || self.range.0 == self.range.1
        {
            return self.range.0;
        }
        if value == start {
            return self.range.0;
        }
        if value == end {
            return self.range.1;
        }
        let span = end - start;
        let offset = value - start;
        let t =
            if (span.is_infinite() || offset.is_infinite()) && start.is_finite() && end.is_finite()
            {
                (value * 0.5 - start * 0.5) / (end * 0.5 - start * 0.5)
            } else {
                offset / span
            };
        let range_start = f64::from(self.range.0);
        pixel(t.mul_add(f64::from(self.range.1) - range_start, range_start))
    }

    /// Performs the ticks operation used by this component.
    pub fn ticks(&self, count: usize) -> Vec<(f64, f32)> {
        let count = count.max(2);
        let span = self.domain.1 - self.domain.0;
        (0..count)
            .map(|index| {
                let t = index as f64 / (count - 1) as f64;
                let value = if index == 0 {
                    self.domain.0
                } else if index == count - 1 {
                    self.domain.1
                } else if span.is_finite() {
                    t.mul_add(span, self.domain.0)
                } else {
                    (1.0 - t).mul_add(self.domain.0, t * self.domain.1)
                };
                (value, self.tick(value))
            })
            .collect()
    }
}

pub(crate) fn expand_flat_domain(min: f64, max: f64) -> (f64, f64) {
    if min != max {
        return (min, max);
    }
    let pad = if max == 0.0 {
        1.0
    } else {
        (max.abs() * 0.1).max(f64::from_bits(1))
    };
    ((min - pad).max(-f64::MAX), (max + pad).min(f64::MAX))
}

#[derive(Clone, Debug, PartialEq)]
/// Fluent native GPUI component for rendering Liora scale point.
pub struct ScalePoint {
    domain: Vec<SharedString>,
    domain_len: usize,
    range: (f32, f32),
}

impl ScalePoint {
    /// Creates `ScalePoint` initialized from the supplied domain, and range.
    pub fn new(domain: Vec<SharedString>, range: (f32, f32)) -> Self {
        let domain_len = domain.len();
        Self {
            domain,
            domain_len,
            range: pixel_range(range),
        }
    }

    /// Build an index-based point scale without cloning/storing every label.
    /// This is useful for dense native charts where label text is painted from
    /// a separate sparse axis-label list, while data points still need stable
    /// original-index positioning.
    pub fn from_len(domain_len: usize, range: (f32, f32)) -> Self {
        Self {
            domain: Vec::new(),
            domain_len,
            range: pixel_range(range),
        }
    }

    /// Returns the visual index for a point-scale domain value.
    pub fn tick_index(&self, index: usize) -> Option<f32> {
        if self.domain_len == 0 || index >= self.domain_len {
            return None;
        }
        // Widen before subtracting, including for reversed or singleton ranges.
        let (start, end) = (f64::from(self.range.0), f64::from(self.range.1));
        if self.domain_len == 1 {
            return Some(((start + end) / 2.0) as f32);
        }
        if index == self.domain_len - 1 {
            return Some(self.range.1);
        }
        let ratio = index as f64 / (self.domain_len - 1) as f64;
        Some(ratio.mul_add(end - start, start) as f32)
    }

    /// Maps a numeric scale value into the configured pixel range.
    pub fn tick(&self, value: &SharedString) -> Option<f32> {
        self.domain
            .iter()
            .position(|label| label == value)
            .and_then(|index| self.tick_index(index))
    }
}

#[derive(Clone, Debug, PartialEq)]
/// Fluent native GPUI component for rendering Liora scale band.
pub struct ScaleBand {
    domain: Vec<SharedString>,
    range: (f32, f32),
    padding_inner: f32,
    padding_outer: f32,
}

impl ScaleBand {
    /// Creates `ScaleBand` initialized from the supplied domain, and range.
    pub fn new(domain: Vec<SharedString>, range: (f32, f32)) -> Self {
        Self {
            domain,
            range: pixel_range(range),
            padding_inner: 0.2,
            padding_outer: 0.1,
        }
    }

    /// Sets the padding inner value used by the component.
    pub fn padding_inner(mut self, padding: f32) -> Self {
        self.padding_inner = if padding.is_nan() {
            0.0
        } else {
            padding.clamp(0.0, 0.95)
        };
        self
    }

    /// Sets the padding outer value used by the component.
    pub fn padding_outer(mut self, padding: f32) -> Self {
        self.padding_outer = if padding.is_finite() {
            padding.max(0.0)
        } else {
            0.0
        };
        self
    }

    // Retain the full step until padding and offset have been applied.
    // Clipping the step first would move bands on extreme reversed ranges.
    fn precise_step(&self) -> f64 {
        if self.domain.is_empty() {
            return 0.0;
        }
        let slots = self.domain.len() as f64 - f64::from(self.padding_inner)
            + f64::from(self.padding_outer) * 2.0;
        (f64::from(self.range.1) - f64::from(self.range.0)) / slots
    }

    /// Returns the signed distance between adjacent band starts.
    /// Empty domains use zero and oversized steps saturate at finite pixel limits.
    pub fn step(&self) -> f32 {
        pixel(self.precise_step())
    }

    /// Returns the signed width excluding inner padding.
    /// Reversed pixel ranges preserve their direction.
    pub fn band_width(&self) -> f32 {
        pixel(self.precise_step() * (1.0 - f64::from(self.padding_inner)))
    }

    /// Maps an in-domain band index to its leading edge.
    /// Outer padding is applied before narrowing to pixel precision.
    pub fn tick_index(&self, index: usize) -> Option<f32> {
        if index >= self.domain.len() {
            return None;
        }
        let offset = f64::from(self.padding_outer) + index as f64;
        Some(pixel(
            self.precise_step().mul_add(offset, f64::from(self.range.0)),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_ranges_and_padding_do_not_poison_other_coordinates() {
        // A bad endpoint falls back independently, preserving the usable edge.
        let range = (f32::NAN, 100.);
        assert_eq!(ScalePoint::from_len(3, range).tick_index(1), Some(50.));
        assert_eq!(ScaleLinear::new((0., 1.), range).tick(0.5), 50.);
        let band = ScaleBand::new(vec!["a".into()], range)
            .padding_inner(f32::NAN)
            .padding_outer(f32::INFINITY);
        assert_eq!(band.tick_index(0), Some(0.));
        assert_eq!(band.band_width(), 100.);
    }

    #[test]
    fn extreme_point_and_band_coordinates_stay_finite_and_reversible() {
        let m = f32::MAX;
        for (start, end) in [(-m, m), (m, -m)] {
            let x = ScalePoint::from_len(3, (start, end));
            assert_eq!(x.tick_index(0), Some(start));
            assert_eq!(x.tick_index(1), Some(0.));
            assert_eq!(x.tick_index(2), Some(end));
            let band = ScaleBand::new(vec!["a".into(), "b".into()], (start, end))
                .padding_inner(0.)
                .padding_outer(0.);
            assert_eq!(band.step(), end);
            assert_eq!(band.band_width(), end);
            assert_eq!(band.tick_index(0), Some(start));
            assert_eq!(band.tick_index(1), Some(0.));
        }
        // A single category still sits in the middle when adding the endpoints overflows.
        assert_eq!(ScalePoint::from_len(1, (m, m)).tick_index(0), Some(m));
        let tiny = ScaleLinear::new((0., f64::from_bits(1)), (2., 100.));
        assert_eq!(tiny.tick(f64::MAX), f32::MAX);
        assert_eq!(tiny.tick(-f64::MAX), -f32::MAX);
        assert_eq!(
            ScaleLinear::new((0., f64::from_bits(1)), (3., 3.)).tick(f64::MAX),
            3.
        );
    }

    #[test]
    fn linear_scale_keeps_extreme_reversed_and_subnormal_geometry() {
        let tiny = f64::from_bits(1);
        for domain in [(-1e308, 1e308), (1e308, -1e308), (0.0, tiny * 4.0)] {
            let scale = ScaleLinear::new(domain, (200.0, 0.0));
            let ticks = scale.ticks(5);
            assert_eq!(ticks.first(), Some(&(domain.0, 200.0)));
            assert_eq!(ticks.last(), Some(&(domain.1, 0.0)));
            assert_eq!(ticks[2].1, 100.0);
            assert!(
                ticks
                    .iter()
                    .all(|(value, position)| value.is_finite() && position.is_finite())
            );
            assert!(ticks.windows(2).all(|pair| pair[0].1 >= pair[1].1));
        }
        let scale = ScaleLinear::new((0.0, 1.0), (-2f32.powi(100), 2f32.powi(101)));
        assert_eq!(scale.tick(1.0 / 3.0), -2f32.powi(46));
        assert_eq!(
            ScaleLinear::new((0.0, 1.0), (-f32::MAX, f32::MAX)).tick(0.5),
            0.0
        );
        assert_eq!(
            ScaleLinear::new((0.0, 10.0), (0.0, 100.0)).tick(15.0),
            150.0
        );
        assert_eq!(
            ScaleLinear::new((1e308, 1.5e308), (0.0, 100.0)).tick(-1e308),
            -400.0
        );
    }

    #[test]
    fn flat_domains_expand_only_equal_endpoints_and_stay_finite() {
        let tiny = f64::from_bits(1);
        assert_eq!(expand_flat_domain(0.0, tiny), (0.0, tiny));
        assert_eq!(expand_flat_domain(3.0, 1.0), (3.0, 1.0));
        for value in [0.0, tiny, -tiny, f64::MAX, -f64::MAX] {
            let (min, max) = expand_flat_domain(value, value);
            assert!(min.is_finite() && max.is_finite() && min < max);
            assert!(min <= value && max >= value);
        }
    }

    #[test]
    fn linear_scale_maps_domain_to_range() {
        let scale = ScaleLinear::new((0.0, 100.0), (200.0, 0.0));
        assert_eq!(scale.tick(0.0), 200.0);
        assert_eq!(scale.tick(50.0), 100.0);
        assert_eq!(scale.tick(100.0), 0.0);
    }

    #[test]
    fn point_scale_handles_single_and_multiple_labels() {
        let one = ScalePoint::new(vec!["A".into()], (0.0, 100.0));
        assert_eq!(one.tick_index(0), Some(50.0));

        let many = ScalePoint::new(vec!["A".into(), "B".into(), "C".into()], (0.0, 100.0));
        assert_eq!(many.tick_index(1), Some(50.0));
        assert_eq!(many.tick(&"C".into()), Some(100.0));

        let index_only = ScalePoint::from_len(3, (0.0, 100.0));
        assert_eq!(index_only.tick_index(2), Some(100.0));
        assert_eq!(index_only.tick(&"C".into()), None);
    }

    #[test]
    fn band_scale_allocates_padded_bands() {
        let scale = ScaleBand::new(vec!["A".into(), "B".into()], (0.0, 120.0))
            .padding_inner(0.2)
            .padding_outer(0.1);
        assert!(scale.band_width() > 0.0);
        assert!(
            scale
                .tick_index(1)
                .zip(scale.tick_index(0))
                .is_some_and(|(second, first)| second > first),
            "both padded band ticks must exist and advance from A to B"
        );
    }
}
