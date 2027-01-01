//! Native color picker with hue, saturation/value and alpha controls
//!
//! Retain the picker as a `gpui::Entity<ColorPicker>` across renders so the popup
//! and the selected color survive redraws

mod panel;

use crate::gpui_compat::element_id;
use gpui::{
    App, Bounds, Context, Element, ElementId, Hsla, IntoElement, MouseButton, Pixels, Point,
    Render, RenderImage, Rgba, SharedString, Window, actions, div, prelude::*, px,
};
use image::{ImageBuffer, Rgba as ImageRgba};
use liora_core::{Config, push_portal};
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use std::sync::Arc;

actions!(
    color_picker,
    [
        #[doc = "Keyboard action that closes the active color picker popup"]
        ColorPickerClose
    ]
);

/// Fluent native GPUI component for rendering Liora color picker
pub struct ColorPicker {
    id: SharedString,
    value: SharedString,
    alpha: f32,
    hue: f32,
    presets: Vec<SharedString>,
    disabled: bool,
    show_label: bool,
    width: Option<Pixels>,
    is_open: bool,
    last_bounds: Option<Bounds<Pixels>>,
    active_surface: Option<panel::ColorSurfaceKind>,
    sv_bounds: Option<Bounds<Pixels>>,
    hue_bounds: Option<Bounds<Pixels>>,
    alpha_bounds: Option<Bounds<Pixels>>,
    sv_image: Option<(u16, Arc<RenderImage>)>,
    hue_image: Option<Arc<RenderImage>>,
    alpha_image: Option<(SharedString, Arc<RenderImage>)>,
    on_change: Option<Arc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>>,
    close_on_click_outside: bool,
    close_on_escape: bool,
}

impl ColorPicker {
    /// Creates `ColorPicker` initialized from the supplied value
    pub fn new(value: impl Into<SharedString>) -> Self {
        let value = value.into();
        Self {
            id: liora_core::unique_id("color-picker"),
            value: Self::normalize_hex(value.as_ref()).unwrap_or_else(|| "#409EFF".into()),
            alpha: 1.0,
            hue: 210.0,
            presets: default_presets(),
            disabled: false,
            show_label: true,
            width: None,
            is_open: false,
            last_bounds: None,
            active_surface: None,
            sv_bounds: None,
            hue_bounds: None,
            alpha_bounds: None,
            sv_image: None,
            hue_image: None,
            alpha_image: None,
            on_change: None,
            close_on_click_outside: true,
            close_on_escape: true,
        }
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the selected color if the supplied hex value is valid
    pub fn value(mut self, value: impl AsRef<str>) -> Self {
        if let Some(value) = Self::normalize_hex(value.as_ref()) {
            self.value = value;
        }
        self
    }

    /// Sets the alpha value used by the component
    pub fn alpha(mut self, alpha: f32) -> Self {
        self.alpha = alpha.clamp(0.0, 1.0);
        self
    }

    /// Sets the hue value used by the component
    pub fn hue(mut self, hue: f32) -> Self {
        self.hue = normalize_hue(hue);
        self
    }

    /// Sets the presets value used by the component
    pub fn presets(mut self, presets: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.presets = presets
            .into_iter()
            .filter_map(|value| {
                let value = value.into();
                Self::normalize_hex(value.as_ref())
            })
            .collect();
        self
    }

    /// Toggles the disabled state and suppresses user interaction when enabled
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Configures whether label is visible in the rendered component
    pub fn show_label(mut self, show_label: bool) -> Self {
        self.show_label = show_label;
        self
    }

    /// Sets the component width token used during GPUI layout
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Applies the predefined width md sizing preset
    pub fn width_md(self) -> Self {
        self.width(px(360.0))
    }

    /// Controls whether Escape closes the popup
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Controls whether a click outside closes the popup
    pub fn close_on_click_outside(mut self, close: bool) -> Self {
        self.close_on_click_outside = close;
        self
    }

    /// Registers GPUI key bindings required for keyboard interaction
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([gpui::KeyBinding::new("escape", ColorPickerClose, None)]);
    }

    fn close_on_escape_action(
        &mut self,
        _: &ColorPickerClose,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_open || !self.close_on_escape || self.disabled {
            cx.propagate();
            return;
        }
        self.is_open = false;
        cx.notify();
    }

    /// Reports a changed RGB value after releasing the picker entity.
    /// The callback may synchronously read or update the same picker.
    pub fn on_change(mut self, f: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Arc::new(f));
        self
    }

    /// Expands three or six hex digits into uppercase `#RRGGBB`
    pub fn normalize_hex(input: &str) -> Option<SharedString> {
        let trimmed = input.trim();
        let raw = trimmed.strip_prefix('#').unwrap_or(trimmed);
        let expanded = match raw.len() {
            3 => raw.chars().flat_map(|ch| [ch, ch]).collect::<String>(),
            6 => raw.to_string(),
            _ => return None,
        };
        if !expanded.chars().all(|ch| ch.is_ascii_hexdigit()) {
            return None;
        }
        Some(format!("#{}", expanded.to_ascii_uppercase()).into())
    }

    /// Returns the rainbow palette and neutral swatches
    pub fn rainbow_palette() -> Vec<SharedString> {
        [
            "#FF0000", "#FF3B00", "#FF7A00", "#FFB800", "#FFFF00", "#B8FF00", "#7AFF00", "#3BFF00",
            "#00FF00", "#00FF7A", "#00FFFF", "#00B8FF", "#007AFF", "#003BFF", "#0000FF", "#3B00FF",
            "#7A00FF", "#B800FF", "#FF00FF", "#FF00B8", "#FF007A", "#FF003B", "#FFFFFF", "#000000",
            "#F2F3F5", "#C0C4CC", "#909399", "#606266", "#303133", "#1F2D3D",
        ]
        .into_iter()
        .map(Into::into)
        .collect()
    }

    /// Formats a hex color and alpha as an RGBA label
    pub fn rgba_display(input: &str, alpha: f32) -> Option<SharedString> {
        let (r, g, b) = Self::hex_rgb(input)?;
        Some(format!("rgba({}, {}, {}, {:.2})", r, g, b, alpha.clamp(0.0, 1.0)).into())
    }

    /// Converts HSV to uppercase `#RRGGBB`
    pub fn hex_from_hsv(hue: f32, saturation: f32, value: f32) -> SharedString {
        let (r, g, b) = hsv_to_rgb(hue, saturation, value);
        format!("#{:02X}{:02X}{:02X}", r, g, b).into()
    }

    /// Parses a hex color into red, green and blue channels
    pub fn hex_rgb(input: &str) -> Option<(u8, u8, u8)> {
        let normalized = Self::normalize_hex(input)?;
        let raw = normalized.as_ref().trim_start_matches('#');
        Some((
            u8::from_str_radix(&raw[0..2], 16).ok()?,
            u8::from_str_radix(&raw[2..4], 16).ok()?,
            u8::from_str_radix(&raw[4..6], 16).ok()?,
        ))
    }

    fn color_at(&self, position: Point<Pixels>) -> Option<SharedString> {
        let bounds = self.sv_bounds?;
        let saturation = ((position.x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
        let value = (1.0 - ((position.y - bounds.top()) / bounds.size.height)).clamp(0.0, 1.0);
        Some(Self::hex_from_hsv(self.hue, saturation, value))
    }

    fn select_hue_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(bounds) = self.hue_bounds {
            let ratio = ((position.y - bounds.top()) / bounds.size.height).clamp(0.0, 1.0);
            self.select_hue(ratio * 360.0, cx);
        }
    }

    fn select_alpha_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(bounds) = self.alpha_bounds {
            let ratio = ((position.x - bounds.left()) / bounds.size.width).clamp(0.0, 1.0);
            self.select_alpha(ratio, cx);
        }
    }

    fn sv_render_image(&mut self) -> Arc<RenderImage> {
        let hue_key = normalize_hue(self.hue).round() as u16;
        if let Some((cached_hue, image)) = &self.sv_image {
            if *cached_hue == hue_key {
                return image.clone();
            }
        }

        let image = render_image_from_pixels(SV_WIDTH, SV_HEIGHT, |x, y| {
            let saturation = if SV_WIDTH <= 1 {
                0.0
            } else {
                x as f32 / (SV_WIDTH - 1) as f32
            };
            let value = if SV_HEIGHT <= 1 {
                1.0
            } else {
                1.0 - y as f32 / (SV_HEIGHT - 1) as f32
            };
            bgra_pixel(hsla_from_hsv(hue_key as f32, saturation, value, 1.0))
        });
        self.sv_image = Some((hue_key, image.clone()));
        image
    }

    fn hue_render_image(&mut self) -> Arc<RenderImage> {
        if let Some(image) = &self.hue_image {
            return image.clone();
        }

        let image = render_image_from_pixels(HUE_WIDTH, HUE_HEIGHT, |_, y| {
            let hue = if HUE_HEIGHT <= 1 {
                0.0
            } else {
                y as f32 / (HUE_HEIGHT - 1) as f32 * 360.0
            };
            bgra_pixel(hsla_from_hsv(hue, 1.0, 1.0, 1.0))
        });
        self.hue_image = Some(image.clone());
        image
    }

    fn alpha_render_image(&mut self) -> Arc<RenderImage> {
        if let Some((cached_value, image)) = &self.alpha_image {
            if cached_value == &self.value {
                return image.clone();
            }
        }

        let base = hex_to_hsla(&self.value).unwrap_or_else(|| hsla_from_hsv(210.0, 0.75, 1.0, 1.0));
        let image = render_image_from_pixels(ALPHA_WIDTH, ALPHA_HEIGHT, |x, y| {
            let alpha = if ALPHA_WIDTH <= 1 {
                1.0
            } else {
                x as f32 / (ALPHA_WIDTH - 1) as f32
            };
            alpha_checker_bgra_pixel(base, x, y, alpha)
        });
        self.alpha_image = Some((self.value.clone(), image.clone()));
        image
    }

    fn select_color(
        picker: &gpui::Entity<Self>,
        color: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Return the entity to GPUI before calling host code, including during a drag.
        let on_change = picker.update(cx, |picker, cx| {
            if picker.disabled || picker.value == color {
                return None;
            }
            picker.value = color.clone();
            cx.notify();
            picker.on_change.clone()
        });
        if let Some(on_change) = on_change {
            on_change(color, window, cx);
        }
    }

    fn select_alpha(&mut self, alpha: f32, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        self.alpha = alpha.clamp(0.0, 1.0);
        cx.notify();
    }

    fn select_hue(&mut self, hue: f32, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        self.hue = normalize_hue(hue);
        cx.notify();
    }
}

impl Render for ColorPicker {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let selected = self.value.clone();
        let swatch_color = hex_to_hsla(&selected)
            .unwrap_or(theme.primary.base)
            .opacity(self.alpha);
        let id = self.id.clone();
        let disabled = self.disabled;
        let entity = cx.entity().clone();

        if !self.is_open || disabled {
            self.active_surface = None;
        }
        if self.is_open && !disabled {
            let bounds = self.last_bounds;
            let panel_id = id.clone();
            let theme_portal = theme.clone();
            let selected_for_panel = selected.clone();
            let presets = self.presets.clone();
            let self_alpha = self.alpha;
            let entity_for_portal = entity.clone();
            let close_on_click_outside = self.close_on_click_outside;

            push_portal(
                move |_window, _cx| {
                    let (top, left) = if let Some(bounds) = bounds {
                        (bounds.bottom() + px(6.0), bounds.left())
                    } else {
                        (px(100.0), px(100.0))
                    };
                    let close_entity = entity_for_portal.clone();
                    let panel = panel::render_color_panel(
                        panel_id.clone(),
                        selected_for_panel.clone(),
                        self_alpha,
                        presets.clone(),
                        theme_portal.clone(),
                        entity_for_portal.clone(),
                    )
                    .absolute()
                    .top(top)
                    .left(left);

                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .bg(gpui::transparent_black())
                        .when(close_on_click_outside, |s| {
                            s.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                close_entity.update(cx, |picker, cx| {
                                    picker.is_open = false;
                                    cx.notify();
                                });
                            })
                        })
                        .child(panel)
                        .into_any_element()
                },
                cx,
            );
        }

        div()
            .flex()
            .items_center()
            .gap_2()
            .when_some(self.width, |s, width| s.w(width))
            .child(
                div()
                    .id(element_id(format!("{}-trigger", id)))
                    .relative()
                    .w(px(40.0))
                    .h(px(40.0))
                    .rounded(px(theme.radius.md))
                    .border_1()
                    .border_color(if self.is_open {
                        theme.primary.base
                    } else {
                        theme.neutral.border
                    })
                    .bg(if disabled {
                        theme.neutral.hover
                    } else {
                        swatch_color
                    })
                    .when(!disabled, |s| {
                        s.focusable()
                            .tab_index(0)
                            .focus_visible(|s| s.border_color(theme.primary.base))
                            .cursor_pointer()
                            .hover(|s| s.cursor_pointer().border_color(theme.primary.base))
                    })
                    .when(disabled, |s| s.cursor_not_allowed().opacity(0.55))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .child(BoundsCapturer {
                                picker: entity.clone(),
                            }),
                    )
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .rounded(px(3.0))
                                    .bg(theme.neutral.card.opacity(0.88))
                                    .p(px(2.0))
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .size(px(12.0))
                                            .color(theme.neutral.icon),
                                    ),
                            ),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            if !this.disabled {
                                this.is_open = !this.is_open;
                                cx.notify();
                            }
                        }),
                    )
                    .on_click(cx.listener(|this, event, _, cx| {
                        if !this.disabled && matches!(event, gpui::ClickEvent::Keyboard(_)) {
                            this.is_open = !this.is_open;
                            cx.notify();
                        }
                    }))
                    .on_action(cx.listener(Self::close_on_escape_action)),
            )
            .when(self.show_label, |s| {
                s.child(
                    div()
                        .text_sm()
                        .font_family("monospace")
                        .text_color(if disabled {
                            theme.neutral.text_3
                        } else {
                            theme.neutral.text_1
                        })
                        .child(
                            ColorPicker::rgba_display(&selected, self.alpha).unwrap_or(selected),
                        ),
                )
            })
    }
}

const SV_WIDTH: u32 = 280;
const SV_HEIGHT: u32 = 180;
const HUE_WIDTH: u32 = 14;
const HUE_HEIGHT: u32 = 180;
const ALPHA_WIDTH: u32 = 280;
const ALPHA_HEIGHT: u32 = 14;

fn render_image_from_pixels(
    width: u32,
    height: u32,
    mut pixel: impl FnMut(u32, u32) -> ImageRgba<u8>,
) -> Arc<RenderImage> {
    let buffer = ImageBuffer::from_fn(width, height, |x, y| pixel(x, y));
    // All three gradients use fixed, nonzero dimensions and emit BGRA directly.
    crate::image::render_bgra(buffer).expect("fixed color picker gradient dimensions")
}

fn bgra_pixel(color: Hsla) -> ImageRgba<u8> {
    let rgba = Rgba::from(color);
    bgra_from_rgba_channels(rgba.r, rgba.g, rgba.b, rgba.a)
}

fn bgra_from_rgba_channels(r: f32, g: f32, b: f32, a: f32) -> ImageRgba<u8> {
    ImageRgba([
        (b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (a.clamp(0.0, 1.0) * 255.0).round() as u8,
    ])
}

fn alpha_checker_bgra_pixel(base: Hsla, x: u32, y: u32, alpha: f32) -> ImageRgba<u8> {
    const CHECKER_SIZE: u32 = 7;
    let checker_is_light = ((x / CHECKER_SIZE) + (y / CHECKER_SIZE)).is_multiple_of(2);
    let checker = if checker_is_light { 1.0 } else { 0.0 };
    let rgba = Rgba::from(base);
    let alpha = alpha.clamp(0.0, 1.0);
    bgra_from_rgba_channels(
        rgba.r * alpha + checker * (1.0 - alpha),
        rgba.g * alpha + checker * (1.0 - alpha),
        rgba.b * alpha + checker * (1.0 - alpha),
        1.0,
    )
}

fn hsla_from_hsv(hue: f32, saturation: f32, value: f32, alpha: f32) -> Hsla {
    let (r, g, b) = hsv_to_rgb(hue, saturation, value);
    Hsla::from(Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: alpha,
    })
}

struct BoundsCapturer {
    picker: gpui::Entity<ColorPicker>,
}

impl Element for BoundsCapturer {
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
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::LayoutId, ()) {
        let mut style = gpui::Style::default();
        style.size.width = gpui::relative(1.0).into();
        style.size.height = gpui::relative(1.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _window: &mut Window,
        cx: &mut App,
    ) {
        self.picker.update(cx, |picker, _| {
            picker.last_bounds = Some(bounds);
        });
    }

    fn paint(
        &mut self,
        _: Option<&gpui::GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.picker.read(cx).is_open {
            return;
        }
        // Capture releases outside the panel and discard an interrupted gesture
        // before the next press can claim a different surface in bubble.
        let picker = self.picker.clone();
        window.on_mouse_event(move |event: &gpui::MouseDownEvent, phase, _, cx| {
            if phase == gpui::DispatchPhase::Capture && event.button == MouseButton::Left {
                picker.update(cx, |picker, _| picker.active_surface = None);
            }
        });
        let picker = self.picker.clone();
        window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, _, cx| {
            if phase == gpui::DispatchPhase::Capture && event.button == MouseButton::Left {
                picker.update(cx, |picker, _| picker.active_surface = None);
            }
        });
    }
}

fn normalize_hue(hue: f32) -> f32 {
    let mut hue = hue % 360.0;
    if hue < 0.0 {
        hue += 360.0;
    }
    hue
}

fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> (u8, u8, u8) {
    let hue = normalize_hue(hue);
    let saturation = saturation.clamp(0.0, 1.0);
    let value = value.clamp(0.0, 1.0);
    let chroma = value * saturation;
    let x = chroma * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let m = value - chroma;
    let (r1, g1, b1) = if hue < 60.0 {
        (chroma, x, 0.0)
    } else if hue < 120.0 {
        (x, chroma, 0.0)
    } else if hue < 180.0 {
        (0.0, chroma, x)
    } else if hue < 240.0 {
        (0.0, x, chroma)
    } else if hue < 300.0 {
        (x, 0.0, chroma)
    } else {
        (chroma, 0.0, x)
    };
    (
        ((r1 + m) * 255.0).round() as u8,
        ((g1 + m) * 255.0).round() as u8,
        ((b1 + m) * 255.0).round() as u8,
    )
}

fn hex_to_hsla(value: &str) -> Option<Hsla> {
    let (r, g, b) = ColorPicker::hex_rgb(value)?;
    Some(gpui::rgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)).into())
}

fn default_presets() -> Vec<SharedString> {
    [
        "#409EFF", "#67C23A", "#E6A23C", "#F56C6C", "#909399", "#000000", "#FFFFFF", "#626AEF",
        "#13C2C2", "#722ED1", "#EB2F96", "#FA541C",
    ]
    .into_iter()
    .map(Into::into)
    .collect()
}

#[cfg(test)]
mod interaction_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_picker_width_md_sets_demo_width() {
        assert_eq!(
            ColorPicker::new("#409eff").width_md().width,
            Some(px(360.0))
        );
    }

    #[test]
    fn alpha_slider_renders_checkerboard_under_transparent_color() {
        let base = gpui::rgb(0xff0000).into();

        let transparent_light = alpha_checker_bgra_pixel(base, 0, 0, 0.0);
        let transparent_dark = alpha_checker_bgra_pixel(base, 7, 0, 0.0);
        let opaque_red = alpha_checker_bgra_pixel(base, 0, 0, 1.0);
        let half_over_dark = alpha_checker_bgra_pixel(base, 7, 0, 0.5);

        assert_eq!(transparent_light.0, [255, 255, 255, 255]);
        assert_eq!(transparent_dark.0, [0, 0, 0, 255]);
        assert_eq!(opaque_red.0, [0, 0, 255, 255]);
        assert_eq!(half_over_dark.0, [0, 0, 128, 255]);
    }
}
