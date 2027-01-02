//! Watermark module.
//!
//! This public module implements the Liora watermark overlay component for repeated background labels. It keeps the reusable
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
    AnyElement, App, Bounds, ElementId, Hsla, IntoElement, Pixels, Point, RenderOnce, ScaledPixels,
    SharedString, TransformationMatrix, ViewElement as Component, Window, div, point, prelude::*,
    px, size,
};
use liora_core::Config;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control watermark placement behavior.
pub enum WatermarkPlacement {
    #[default]
    /// Places the watermark in the cover region.
    Cover,
    /// Places the watermark in the header region.
    Header,
    /// Places the watermark in the footer region.
    Footer,
}

#[derive(Clone, Copy, Debug, PartialEq)]
/// Normalized origin for watermark rotation and skew transforms.
pub struct WatermarkTransformOrigin {
    /// Horizontal origin from `0.0` (left) to `1.0` (right).
    pub x: f32,
    /// Vertical origin from `0.0` (top) to `1.0` (bottom).
    pub y: f32,
}

impl WatermarkTransformOrigin {
    /// Tile center transform origin.
    pub const CENTER: Self = Self { x: 0.5, y: 0.5 };
    /// Tile top-left transform origin.
    pub const TOP_LEFT: Self = Self { x: 0.0, y: 0.0 };

    /// Creates a normalized transform origin. Values outside `0.0..=1.0` are clamped.
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }.clamped()
    }

    fn clamped(self) -> Self {
        Self {
            x: self.x.clamp(0.0, 1.0),
            y: self.y.clamp(0.0, 1.0),
        }
    }
}

/// Fluent native GPUI component for rendering Liora watermark.
pub struct Watermark {
    id: ElementId,
    content: AnyElement,
    text: SharedString,
    placement: WatermarkPlacement,
    opacity: f32,
    color: Option<Hsla>,
    gap_x: Pixels,
    gap_y: Pixels,
    rotate_degrees: f32,
    skew_x_degrees: f32,
    skew_y_degrees: f32,
    transform_origin: WatermarkTransformOrigin,
    z_index: i32,
    rows: usize,
    columns: usize,
}

impl Watermark {
    /// Creates `Watermark` initialized from the supplied content, and text.
    #[track_caller]
    pub fn new(content: impl IntoElement, text: impl Into<SharedString>) -> Self {
        Self {
            id: std::panic::Location::caller().into(),
            content: content.into_any_element(),
            text: text.into(),
            placement: WatermarkPlacement::Cover,
            opacity: 0.16,
            color: None,
            gap_x: px(96.0),
            gap_y: px(72.0),
            rotate_degrees: -22.0,
            skew_x_degrees: 0.0,
            skew_y_degrees: 0.0,
            transform_origin: WatermarkTransformOrigin::CENTER,
            z_index: 10,
            rows: 4,
            columns: 4,
        }
    }

    /// Sets a stable identity for watermarks built by the same factory or loop.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Selects the popup, label, or overlay placement.
    pub fn placement(mut self, placement: WatermarkPlacement) -> Self {
        self.placement = placement;
        self
    }
    /// Sets the header value used by the component.
    pub fn header(self) -> Self {
        self.placement(WatermarkPlacement::Header)
    }
    /// Sets the footer value used by the component.
    pub fn footer(self) -> Self {
        self.placement(WatermarkPlacement::Footer)
    }
    /// Sets the opacity value used by the component.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }
    /// Applies an explicit color instead of the theme-derived default.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    /// Sets the spacing between child elements.
    pub fn gap(mut self, x: impl Into<Pixels>, y: impl Into<Pixels>) -> Self {
        self.gap_x = x.into().max(px(8.0));
        self.gap_y = y.into().max(px(8.0));
        self
    }
    /// Sets the clockwise rotation, in degrees, applied to each rendered watermark tile.
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.rotate_degrees = degrees;
        self
    }
    /// Sets the horizontal skew/tilt angle, in degrees, applied to each watermark tile.
    pub fn skew_x(mut self, degrees: f32) -> Self {
        self.skew_x_degrees = degrees;
        self
    }
    /// Sets the vertical skew/tilt angle, in degrees, applied to each watermark tile.
    pub fn skew_y(mut self, degrees: f32) -> Self {
        self.skew_y_degrees = degrees;
        self
    }
    /// Sets both horizontal and vertical skew/tilt angles, in degrees.
    pub fn skew(mut self, x_degrees: f32, y_degrees: f32) -> Self {
        self.skew_x_degrees = x_degrees;
        self.skew_y_degrees = y_degrees;
        self
    }
    /// Sets the normalized transform origin used by rotation and skew, where `(0.5, 0.5)` is the tile center.
    pub fn rotation_center(mut self, x: f32, y: f32) -> Self {
        self.transform_origin = WatermarkTransformOrigin::new(x, y);
        self
    }
    /// Sets the normalized transform origin used by rotation and skew.
    pub fn transform_origin(mut self, origin: WatermarkTransformOrigin) -> Self {
        self.transform_origin = origin.clamped();
        self
    }
    /// Sets the density value used by the component.
    pub fn density(mut self, rows: usize, columns: usize) -> Self {
        self.rows = rows.max(1);
        self.columns = columns.max(1);
        self
    }
    /// Sets the z index value used by the component.
    pub fn z_index(mut self, z: i32) -> Self {
        self.z_index = z;
        self
    }
    /// Performs the tile count operation used by this component.
    pub fn tile_count(&self) -> usize {
        match self.placement {
            WatermarkPlacement::Cover => self.rows.saturating_mul(self.columns),
            WatermarkPlacement::Header | WatermarkPlacement::Footer => self.columns,
        }
    }
}

impl RenderOnce for Watermark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let color = self
            .color
            .unwrap_or(theme.neutral.text_3)
            .opacity(self.opacity);
        let count = self.tile_count();
        let id = window.with_id(self.id, |window| {
            liora_core::stable_unique_id("watermark", "watermark", window, cx)
        });
        let transform = WatermarkTileTransform {
            rotate_degrees: self.rotate_degrees,
            skew_x_degrees: self.skew_x_degrees,
            skew_y_degrees: self.skew_y_degrees,
            origin: self.transform_origin,
        };
        // Keep only the current SVG for each mounted instance, including text updates.
        let (svg_key, svg) = window.with_global_id(id.clone().into(), |id, window| {
            window.with_element_state_mut(id, |slot, _| WatermarkSvg::resolve(slot, self.text))
        });
        let step = point(
            WATERMARK_TILE_WIDTH + self.gap_x,
            WATERMARK_TILE_HEIGHT + self.gap_y,
        );
        let overlay = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .overflow_hidden()
            .when(self.placement == WatermarkPlacement::Header, |s| {
                s.bottom_auto().h(px(72.0))
            })
            .when(self.placement == WatermarkPlacement::Footer, |s| {
                s.top_auto().h(px(72.0))
            })
            .p_4()
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        if color.a <= 0. || svg.is_empty() {
                            return;
                        }
                        let mask = window.content_mask().bounds;
                        for tile in transform.visible_tiles(bounds, mask, step, count) {
                            let matrix = transform.matrix(tile, window.scale_factor());
                            let _ = window.paint_svg(
                                tile,
                                svg_key.clone(),
                                Some(svg.as_ref()),
                                matrix,
                                color,
                                cx,
                            );
                        }
                    },
                )
                .size_full(),
            );
        div()
            .id(id)
            .relative()
            .overflow_hidden()
            .child(self.content)
            .child(overlay)
    }
}

const WATERMARK_TILE_WIDTH: Pixels = px(160.0);
const WATERMARK_TILE_HEIGHT: Pixels = px(42.0);
const WATERMARK_TILE_FONT_SIZE: f32 = 14.0;
const WATERMARK_MAX_SKEW_DEGREES: f32 = 75.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct WatermarkTileTransform {
    rotate_degrees: f32,
    skew_x_degrees: f32,
    skew_y_degrees: f32,
    origin: WatermarkTransformOrigin,
}

impl WatermarkTileTransform {
    fn matrix(self, bounds: Bounds<Pixels>, scale: f32) -> TransformationMatrix {
        watermark_transformation_matrix(
            bounds,
            scale,
            self.rotate_degrees,
            self.skew_x_degrees,
            self.skew_y_degrees,
            self.origin,
        )
    }

    fn visible_tiles(
        self,
        bounds: Bounds<Pixels>,
        mask: Bounds<Pixels>,
        step: Point<Pixels>,
        count: usize,
    ) -> impl Iterator<Item = Bounds<Pixels>> {
        let dimensions = size(WATERMARK_TILE_WIDTH, WATERMARK_TILE_HEIGHT);
        // Match the original flex-wrap packing, even when the content is narrower than one tile.
        let columns = (((bounds.size.width - WATERMARK_TILE_WIDTH) / step.x).floor() as usize)
            .saturating_add(1);
        let first = Bounds::new(bounds.origin, dimensions);
        let matrix = self.matrix(first, 1.);
        let corners = [
            first.origin,
            first.top_right(),
            first.bottom_left(),
            first.bottom_right(),
        ]
        .map(|p| matrix.apply(p));
        let min = corners.iter().fold(corners[0], |min, p| min.min(p));
        let max = corners.iter().fold(corners[0], |max, p| max.max(p));
        // The transformed envelope translates by the same pitch as the unrotated tile.
        let range =
            |low: Pixels, high: Pixels, start: Pixels, end: Pixels, pitch: Pixels, limit: usize| {
                let from = (((start - high) / pitch).floor() + 1.) as usize;
                let to = (((end - low) / pitch).ceil() as usize).min(limit);
                from..to
            };
        let xs = range(min.x, max.x, mask.left(), mask.right(), step.x, columns);
        let ys = range(
            min.y,
            max.y,
            mask.top(),
            mask.bottom(),
            step.y,
            if mask.is_empty() || xs.is_empty() {
                0
            } else {
                count.div_ceil(columns)
            },
        );
        ys.flat_map(move |row| {
            let stop = xs.end.min(count - row * columns);
            (xs.start..stop).map(move |column| {
                let offset = point(step.x * column as f32, step.y * row as f32);
                Bounds::new(bounds.origin + offset, dimensions)
            })
        })
    }
}

struct WatermarkSvg {
    text: SharedString,
    key: SharedString,
    data: Arc<[u8]>,
}

impl WatermarkSvg {
    fn resolve(slot: &mut Option<Self>, text: SharedString) -> (SharedString, Arc<[u8]>) {
        if slot.as_ref().is_some_and(|entry| entry.text != text) {
            *slot = None;
        }
        let entry = slot.get_or_insert_with(|| {
            let key = WatermarkSvgKey {
                text: &text,
                width: WATERMARK_TILE_WIDTH.ceil().as_f32() as u32,
                height: WATERMARK_TILE_HEIGHT.ceil().as_f32() as u32,
            };
            Self {
                key: format!(
                    "liora-watermark-{}-{}-{:016x}.svg",
                    key.width,
                    key.height,
                    stable_watermark_hash(&key)
                )
                .into(),
                data: if text.is_empty() {
                    Arc::from([])
                } else {
                    Arc::from(watermark_svg_document(&key).into_bytes())
                },
                text,
            }
        });
        (entry.key.clone(), entry.data.clone())
    }
}

struct WatermarkSvgKey<'a> {
    text: &'a str,
    width: u32,
    height: u32,
}

fn stable_watermark_hash(key: &WatermarkSvgKey<'_>) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in key.text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash ^= u64::from(key.width);
    hash = hash.wrapping_mul(0x100000001b3);
    hash ^= u64::from(key.height);
    hash
}

fn watermark_svg_document(key: &WatermarkSvgKey<'_>) -> String {
    let escaped = escape_svg_text(key.text);
    let x = key.width as f32 / 2.0;
    let y = key.height as f32 / 2.0 + WATERMARK_TILE_FONT_SIZE / 2.8;
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><text x="{x:.2}" y="{y:.2}" text-anchor="middle" font-family="-apple-system, BlinkMacSystemFont, Segoe UI, sans-serif" font-size="{font_size:.2}" font-weight="700" fill="black">{escaped}</text></svg>"#,
        width = key.width,
        height = key.height,
        x = x,
        y = y,
        font_size = WATERMARK_TILE_FONT_SIZE,
        escaped = escaped
    )
}

fn escape_svg_text(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

fn watermark_transformation_matrix(
    bounds: Bounds<Pixels>,
    scale_factor: f32,
    rotate_degrees: f32,
    skew_x_degrees: f32,
    skew_y_degrees: f32,
    origin: WatermarkTransformOrigin,
) -> TransformationMatrix {
    let origin = origin.clamped();
    let scaled_bounds = bounds.scale(scale_factor);
    let transform_origin = point(
        ScaledPixels(scaled_bounds.origin.x.0 + scaled_bounds.size.width.0 * origin.x),
        ScaledPixels(scaled_bounds.origin.y.0 + scaled_bounds.size.height.0 * origin.y),
    );
    TransformationMatrix::unit()
        .translate(transform_origin)
        .rotate(gpui::radians(rotate_degrees.to_radians()))
        .compose(skew_matrix(skew_x_degrees, skew_y_degrees))
        .translate(Point::new(
            ScaledPixels(-transform_origin.x.0),
            ScaledPixels(-transform_origin.y.0),
        ))
}

fn skew_matrix(skew_x_degrees: f32, skew_y_degrees: f32) -> TransformationMatrix {
    let skew_x = clamp_skew_degrees(skew_x_degrees).to_radians().tan();
    let skew_y = clamp_skew_degrees(skew_y_degrees).to_radians().tan();
    TransformationMatrix {
        rotation_scale: [[1.0, skew_x], [skew_y, 1.0]],
        translation: [0.0, 0.0],
    }
}

fn clamp_skew_degrees(degrees: f32) -> f32 {
    degrees.clamp(-WATERMARK_MAX_SKEW_DEGREES, WATERMARK_MAX_SKEW_DEGREES)
}

impl IntoElement for Watermark {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn watermark_tracks_density_and_opacity() {
        let watermark = Watermark::new("body", "CONFIDENTIAL")
            .density(3, 5)
            .opacity(2.0);
        assert_eq!(watermark.tile_count(), 15);
        assert_eq!(watermark.opacity, 1.0);
    }
    #[test]
    fn watermark_header_uses_columns_only() {
        let watermark = Watermark::new("body", "LIORA").header().density(8, 3);
        assert_eq!(watermark.tile_count(), 3);
    }

    #[test]
    fn large_cover_only_visits_visible_tiles_and_preserves_the_last_partial_row() {
        let transform = WatermarkTileTransform {
            rotate_degrees: 0.,
            skew_x_degrees: 0.,
            skew_y_degrees: 0.,
            origin: WatermarkTransformOrigin::CENTER,
        };
        let step = point(px(200.), px(60.));
        let bounds = Bounds::new(point(px(16.), px(16.)), size(px(19_960.), px(60_000.)));
        let clip = |x, y| Bounds::new(point(px(x), px(y)), size(px(400.), px(120.)));
        // The density budget permits 100 columns by 1,000 rows. The viewport spans two of each.
        let cells = |x, y, count| {
            transform
                .visible_tiles(bounds, clip(x, y), step, count)
                .map(|tile| tile.origin)
                .collect::<Vec<_>>()
        };
        assert_eq!(cells(16., 16., 100_000).len(), 4);
        assert_eq!(
            cells(10_016., 30_016., 100_000),
            [
                point(px(10_016.), px(30_016.)),
                point(px(10_216.), px(30_016.)),
                point(px(10_016.), px(30_076.)),
                point(px(10_216.), px(30_076.)),
            ]
        );
        assert_eq!(cells(16., 59_956., 99_901), [point(px(16.), px(59_956.))]);
        assert!(cells(16., 60_016., 100_000).is_empty());
        assert!(cells(20_016., 16., 100_000).is_empty());
        // Rotation can bring a nominally clipped tile back into view.
        let rotated = WatermarkTileTransform {
            rotate_degrees: 90.,
            ..transform
        };
        assert_eq!(
            rotated
                .visible_tiles(bounds, clip(16., 60.), step, 1)
                .count(),
            1
        );
        assert!(cells(16., 60., 1).is_empty());
    }

    #[test]
    fn replacing_the_text_drops_the_previous_svg() {
        let mut slot = None;
        let (_, first) = WatermarkSvg::resolve(&mut slot, "one".into());
        let weak = Arc::downgrade(&first);
        assert!(Arc::ptr_eq(
            &first,
            &WatermarkSvg::resolve(&mut slot, "one".into()).1
        ));
        drop(first);
        WatermarkSvg::resolve(&mut slot, "two".into());
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn watermark_tracks_transform_builders() {
        let watermark = Watermark::new("body", "LIORA")
            .rotate(-32.0)
            .skew(12.0, -4.0)
            .rotation_center(0.25, 0.75);
        assert_eq!(watermark.rotate_degrees, -32.0);
        assert_eq!(watermark.skew_x_degrees, 12.0);
        assert_eq!(watermark.skew_y_degrees, -4.0);
        assert_eq!(
            watermark.transform_origin,
            WatermarkTransformOrigin { x: 0.25, y: 0.75 }
        );
    }

    #[test]
    fn watermark_transform_matrix_contains_rotation_skew_and_custom_origin() {
        let bounds = Bounds::new(point(px(10.0), px(20.0)), gpui::size(px(100.0), px(40.0)));
        let matrix = watermark_transformation_matrix(
            bounds,
            1.0,
            30.0,
            10.0,
            0.0,
            WatermarkTransformOrigin::new(0.0, 0.0),
        );
        assert_ne!(matrix, TransformationMatrix::unit());
        assert!(matrix.rotation_scale[0][1].abs() > 0.1);
        assert!(matrix.translation[0].abs() > 0.0 || matrix.translation[1].abs() > 0.0);
    }

    #[test]
    fn watermark_svg_cache_preserves_unicode_and_escapes_xml() {
        let key = WatermarkSvgKey {
            text: "保密 & <draft>",
            width: 160,
            height: 42,
        };
        let svg = watermark_svg_document(&key);
        assert!(svg.contains("保密"));
        assert!(svg.contains("&amp;"));
        assert!(svg.contains("&lt;draft&gt;"));
    }

    struct ChildState {
        focus: gpui::FocusHandle,
        presses: usize,
    }

    struct RetainedChild {
        index: usize,
        observed: std::rc::Rc<std::cell::RefCell<Vec<Option<gpui::Entity<ChildState>>>>>,
    }

    impl RenderOnce for RetainedChild {
        fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
            let state = window.use_keyed_state("watermark-child-state", cx, |_, cx| ChildState {
                focus: cx.focus_handle().tab_stop(true),
                presses: 0,
            });
            self.observed.borrow_mut()[self.index] = Some(state.clone());
            let focus = state.read(cx).focus.clone();
            div()
                .id("watermark-child")
                .debug_selector(move || format!("watermark-child-{}", self.index))
                .w(px(160.0))
                .h(px(40.0))
                .track_focus(&focus)
                .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                    state.update(cx, |state, _| state.presses += 1);
                    window.focus(&focus, cx);
                })
        }
    }

    impl IntoElement for RetainedChild {
        type Element = Component<Self>;

        fn into_element(self) -> Self::Element {
            Component::new(self)
        }
    }

    struct WatermarkIdentityTest {
        updated: bool,
        explicit_ids: bool,
        observed: std::rc::Rc<std::cell::RefCell<Vec<Option<gpui::Entity<ChildState>>>>>,
    }

    impl gpui::Render for WatermarkIdentityTest {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let child = |index| RetainedChild {
                index,
                observed: self.observed.clone(),
            };
            let text = if self.updated { "UPDATED" } else { "SAME" };
            if self.explicit_ids {
                return div().flex().children((0..2).map(|index| {
                    Watermark::new(child(index), text)
                        .id(if index == 0 {
                            "first-watermark"
                        } else {
                            "second-watermark"
                        })
                        .opacity(if self.updated { 0.3 } else { 0.1 })
                }));
            }
            div().flex().children([
                Watermark::new(child(0), text).opacity(if self.updated { 0.3 } else { 0.1 }),
                Watermark::new(child(1), "SAME").rotate(if self.updated { 30.0 } else { -22.0 }),
            ])
        }
    }

    fn press_child(window: &mut gpui::VisualTestContext, index: usize) -> Result<(), &'static str> {
        let position = window
            .debug_bounds(if index == 0 {
                "watermark-child-0"
            } else {
                "watermark-child-1"
            })
            .ok_or("visible child")?
            .center();
        window.update(|window, cx| {
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                    position,
                    button: gpui::MouseButton::Left,
                    modifiers: gpui::Modifiers::none(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    position,
                    button: gpui::MouseButton::Left,
                    modifiers: gpui::Modifiers::none(),
                    click_count: 1,
                }),
                cx,
            );
        });
        Ok(())
    }

    fn assert_watermark_child_retention(
        explicit_ids: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let observed = std::rc::Rc::new(std::cell::RefCell::new(vec![None, None]));
        let handle = app.add_window({
            let observed = observed.clone();
            move |_, _| WatermarkIdentityTest {
                updated: false,
                explicit_ids,
                observed,
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let first = observed.borrow()[0].clone().expect("first child state");
        let second = observed.borrow()[1].clone().expect("second child state");
        assert_ne!(
            first, second,
            "same-content Watermarks must isolate descendants"
        );
        press_child(&mut window, 0)?;
        window.update(|window, cx| {
            assert_eq!(first.read(cx).presses, 1);
            assert_eq!(second.read(cx).presses, 0);
            assert!(first.read(cx).focus.is_focused(window));
        });
        handle.update(&mut app, |view, _, cx| {
            view.updated = true;
            cx.notify();
        })?;
        window.update(|window, cx| window.draw(cx));
        assert_eq!(
            observed.borrow()[0].as_ref(),
            Some(&first),
            "first child state was recreated"
        );
        assert_eq!(
            observed.borrow()[1].as_ref(),
            Some(&second),
            "second child state was recreated"
        );
        window.update(|window, cx| {
            assert_eq!(first.read(cx).presses, 1);
            assert!(first.read(cx).focus.is_focused(window));
        });
        press_child(&mut window, 1)?;
        window.update(|window, cx| {
            assert_eq!(first.read(cx).presses, 1);
            assert_eq!(second.read(cx).presses, 1);
            assert!(second.read(cx).focus.is_focused(window));
            assert!(!first.read(cx).focus.is_focused(window));
        });
        app.quit();
        Ok(())
    }

    #[test]
    fn watermark_retains_child_focus_and_state_after_text_and_style_updates()
    -> Result<(), Box<dyn std::error::Error>> {
        assert_watermark_child_retention(false)
    }

    #[test]
    fn watermark_factory_ids_keep_same_content_instances_independent()
    -> Result<(), Box<dyn std::error::Error>> {
        assert_watermark_child_retention(true)
    }
}
