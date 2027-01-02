//! Preview module.
//!
//! This public module implements the Liora image preview overlay component. It keeps the reusable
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

use crate::image::{
    ImageLoadingStyle, ImageRoundOptions, ImageSource, ImageState, RasterImageElement,
    load_embedded_render_image, load_image_state, load_render_image, render_image_loading,
};
use crate::motion::{FadeDirection, MotionDuration, fade, pop_in};
use crate::{Button, Toolbar, ToolbarButton};
use gpui::{
    AnyElement, AnyWindowHandle, App, BoxShadow, FocusHandle, Global, IntoElement, KeyBinding,
    ObjectFit, Pixels, RenderImage, RenderOnce, SharedString, Size, ViewElement as Component,
    WeakFocusHandle, Window, actions, div, prelude::*, px, size,
};
use liora_core::{Config, push_portal};
use std::{path::PathBuf, sync::Arc, time::Duration};

actions!(
    preview,
    [
        #[doc = "Keyboard action that closes the active image preview overlay."]
        PreviewClose
    ]
);

/// Fluent native GPUI component for rendering Liora preview.
pub struct Preview {
    src: Option<ImageSource>,
    image: Option<Arc<RenderImage>>,
    trigger: Option<AnyElement>,
    hover_effect: bool,
    close_on_click_outside: bool,
    close_on_escape: bool,
    show_loading: bool,
    loading_style: ImageLoadingStyle,
}

/// Fluent native GPUI component for rendering Liora active image preview.
pub struct ActiveImagePreview {
    // The modal and its focus belong to the window that opened the raster.
    owner: AnyWindowHandle,
    zoom: PreviewZoom,
    close_focus: FocusHandle,
    previous_focus: Option<WeakFocusHandle>,
    src: Option<ImageSource>,
    image: Option<Arc<RenderImage>>,
    closing: bool,
    close_on_click_outside: bool,
    close_on_escape: bool,
    show_loading: bool,
    loading_style: ImageLoadingStyle,
}

impl ActiveImagePreview {
    fn is_active(&self) -> bool {
        self.image.is_some() || (self.show_loading && self.src.is_some())
    }
}

impl Global for ActiveImagePreview {}

// Offsets are fractions of the fitted frame so the selected region survives
// a window resize. Zooming back to 1x always restores the original placement.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PreviewZoom {
    scale: f32,
    offset: gpui::Point<f32>,
}

impl Default for PreviewZoom {
    fn default() -> Self {
        Self {
            scale: 1.,
            offset: gpui::point(0., 0.),
        }
    }
}

impl PreviewZoom {
    fn zoom_at(&mut self, anchor: gpui::Point<f32>, delta: f32) {
        let next = (self.scale * (delta / 240.).exp2()).clamp(1., 8.);
        if !next.is_finite() || next == self.scale {
            return;
        }
        let shift = |cursor: f32, offset: f32| {
            (cursor - (cursor - offset) * (next / self.scale)).clamp(1. - next, 0.)
        };
        self.offset = gpui::point(
            shift(anchor.x, self.offset.x),
            shift(anchor.y, self.offset.y),
        );
        self.scale = next;
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn image_bounds(&self, frame: gpui::Bounds<Pixels>) -> gpui::Bounds<Pixels> {
        gpui::Bounds::new(
            gpui::point(
                frame.left() + frame.size.width * self.offset.x,
                frame.top() + frame.size.height * self.offset.y,
            ),
            size(
                frame.size.width * self.scale,
                frame.size.height * self.scale,
            ),
        )
    }
}

impl Preview {
    /// Creates `Preview` initialized from the supplied src.
    pub fn new(src: impl Into<SharedString>) -> Self {
        Self {
            src: Some(ImageSource::from_input(src)),
            image: None,
            trigger: None,
            hover_effect: true,
            close_on_click_outside: true,
            close_on_escape: true,
            show_loading: true,
            loading_style: ImageLoadingStyle::default(),
        }
    }

    /// Creates or applies an empty-state visual treatment.
    pub fn empty() -> Self {
        Self {
            src: None,
            image: None,
            trigger: None,
            hover_effect: true,
            close_on_click_outside: true,
            close_on_escape: true,
            show_loading: true,
            loading_style: ImageLoadingStyle::default(),
        }
    }

    /// Creates a preview from encoded image bytes bundled with the application.
    /// Decoded pixels share the same cache as an Image using those bytes.
    pub fn embedded(bytes: &'static [u8]) -> Self {
        Self::from_render_image(load_embedded_render_image(bytes))
    }

    pub(crate) fn from_render_image(image: Option<Arc<RenderImage>>) -> Self {
        Self {
            image,
            ..Self::empty()
        }
    }

    pub(crate) fn with_source(mut self, source: ImageSource) -> Self {
        self.src = Some(source);
        self
    }

    /// Enables or disables the built-in loading indicator shown inside the
    /// preview modal when opening an asynchronous image that is still loading.
    ///
    /// Defaults to `true`.
    pub fn loading(mut self, enabled: bool) -> Self {
        self.show_loading = enabled;
        self
    }

    /// Selects the [`ImageLoadingStyle`] used when the preview overlay renders
    /// a loading state for an asynchronous image source.
    ///
    /// Defaults to [`ImageLoadingStyle::Spinner`].
    pub fn loading_style(mut self, style: ImageLoadingStyle) -> Self {
        self.loading_style = style;
        self
    }

    /// Returns whether the preview loading indicator is enabled.
    ///
    /// Defaults to `true`.
    pub fn is_loading_enabled(&self) -> bool {
        self.show_loading
    }

    /// Returns the configured [`ImageLoadingStyle`] for this preview.
    ///
    /// Defaults to [`ImageLoadingStyle::Spinner`].
    pub fn current_loading_style(&self) -> ImageLoadingStyle {
        self.loading_style
    }

    /// Sets the image or preview source.
    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = Some(ImageSource::from_input(src));
        self.image = None;
        self
    }

    /// Sets the local filesystem path.
    pub fn file(mut self, path: impl Into<PathBuf>) -> Self {
        self.src = Some(ImageSource::File(path.into()));
        self.image = None;
        self
    }

    /// Creates a component source from a local file path.
    pub fn local(path: impl Into<PathBuf>) -> Self {
        Self::empty().file(path)
    }

    /// Adds a child element to the component body.
    pub fn child(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Sets the hover effect value used by the component.
    pub fn hover_effect(mut self, enabled: bool) -> Self {
        self.hover_effect = enabled;
        self
    }

    /// Toggles whether the popup closes when escape occurs.
    pub fn close_on_escape(mut self, close: bool) -> Self {
        self.close_on_escape = close;
        self
    }

    /// Toggles whether the popup closes when click outside occurs.
    pub fn close_on_click_outside(mut self, close: bool) -> Self {
        self.close_on_click_outside = close;
        self
    }

    /// Returns the configured image source, if one is available.
    pub fn source(&self) -> Option<&ImageSource> {
        self.src.as_ref()
    }

    /// Returns whether this value currently has trigger.
    pub fn has_trigger(&self) -> bool {
        self.trigger.is_some()
    }

    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        cx.bind_keys([KeyBinding::new("escape", PreviewClose, None)]);
        cx.on_action(|_: &PreviewClose, cx| {
            close_active_preview_if_escape_enabled(cx);
        });
        // A closing host window must also release the active raster and focus handles.
        cx.on_window_closed(|cx, window_id| {
            if cx
                .try_global::<ActiveImagePreview>()
                .is_some_and(|preview| preview.owner.window_id() == window_id)
            {
                cx.remove_global::<ActiveImagePreview>();
            }
        })
        .detach();
    }
}

/// Renders the render image preview layer into native GPUI elements.
pub fn render_image_preview(window: &mut Window, cx: &mut App) {
    let Some((
        src,
        image,
        zoom,
        closing,
        close_on_click_outside,
        close_on_escape,
        close_focus,
        show_loading,
        loading_style,
    )) = cx.try_global::<ActiveImagePreview>().and_then(|preview| {
        if preview.owner != window.window_handle() || !preview.is_active() {
            return None;
        }
        Some((
            preview.src.clone(),
            preview.image.clone(),
            preview.zoom,
            preview.closing,
            preview.close_on_click_outside,
            preview.close_on_escape,
            preview.close_focus.clone(),
            preview.show_loading,
            preview.loading_style,
        ))
    })
    else {
        return;
    };

    // Resolve pending remote/file sources live while the overlay is open so
    // the loading frame transitions directly into the full-resolution image.
    let resolved_state = if let Some(image) = image {
        ImageState::Ready(image)
    } else if let Some(source) = src.as_ref() {
        let state = load_image_state(source, window, cx);
        if let ImageState::Ready(ref img) = state
            && cx.has_global::<ActiveImagePreview>()
        {
            cx.global_mut::<ActiveImagePreview>().image = Some(img.clone());
        }
        state
    } else {
        return;
    };

    if matches!(resolved_state, ImageState::Loading) && !show_loading {
        return;
    }

    let theme = cx.global::<Config>().theme.clone();
    let image = match resolved_state {
        ImageState::Ready(image) => Some(image),
        ImageState::Loading => None,
        ImageState::Failed => {
            push_portal(
                move |_window, _cx| {
                    let overlay_motion = if closing {
                        FadeDirection::Out
                    } else {
                        FadeDirection::In
                    };
                    fade(
                        if closing {
                            "liora-preview-overlay-exit"
                        } else {
                            "liora-preview-overlay-enter"
                        },
                        overlay_motion,
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(gpui::black().opacity(0.55))
                            .when(close_on_escape, |s| {
                                s.on_action(|_: &PreviewClose, _, cx| {
                                    close_active_preview(cx);
                                })
                            })
                            .when(close_on_click_outside, |s| {
                                s.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                    close_active_preview(cx);
                                    cx.stop_propagation();
                                })
                            })
                            .child(
                                div()
                                    .w(px(280.0))
                                    .h(px(180.0))
                                    .rounded(px(theme.radius.lg))
                                    .bg(gpui::black().opacity(0.72))
                                    .border_1()
                                    .border_color(gpui::white().opacity(0.22))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_sm()
                                    .text_color(gpui::white().opacity(0.85))
                                    .child("图片加载失败"),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .top(px(12.))
                                    .right(px(12.))
                                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation()
                                    })
                                    .child(
                                        Button::new("Close preview")
                                            .id("liora-preview-close")
                                            .icon_only(liora_icons_lucide::IconName::X)
                                            .aria_label("Close preview")
                                            .track_focus(&close_focus)
                                            .on_click(|_, _, cx| close_active_preview(cx)),
                                    ),
                            ),
                    )
                    .into_any_element()
                },
                cx,
            );
            return;
        }
    };

    let Some(image) = image else {
        push_portal(
            move |_window, _cx| {
                let overlay_motion = if closing {
                    FadeDirection::Out
                } else {
                    FadeDirection::In
                };
                fade(
                    if closing {
                        "liora-preview-overlay-exit"
                    } else {
                        "liora-preview-overlay-enter"
                    },
                    overlay_motion,
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(gpui::black().opacity(0.55))
                        .on_scroll(|_, _, cx| cx.stop_propagation())
                        .when(close_on_escape, |s| {
                            s.on_action(|_: &PreviewClose, _, cx| {
                                close_active_preview(cx);
                            })
                        })
                        .when(close_on_click_outside, |s| {
                            s.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                close_active_preview(cx);
                                cx.stop_propagation();
                            })
                        })
                        .child(pop_in(
                            "liora-preview-loading-frame",
                            div()
                                .w(px(320.0))
                                .h(px(210.0))
                                .rounded(px(theme.radius.lg))
                                .bg(gpui::black().opacity(0.68))
                                .border_1()
                                .border_color(gpui::white().opacity(0.22))
                                .overflow_hidden()
                                .shadow(preview_image_frame_shadow())
                                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .child(render_image_loading(
                                    &theme,
                                    loading_style,
                                    px(theme.radius.lg),
                                    true,
                                )),
                        ))
                        .child(
                            div()
                                .absolute()
                                .top(px(12.))
                                .right(px(12.))
                                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation()
                                })
                                .child(
                                    Button::new("Close preview")
                                        .id("liora-preview-close")
                                        .icon_only(liora_icons_lucide::IconName::X)
                                        .aria_label("Close preview")
                                        .track_focus(&close_focus)
                                        .on_click(|_, _, cx| close_active_preview(cx)),
                                ),
                        ),
                )
                .into_any_element()
            },
            cx,
        );
        return;
    };
    push_portal(
        move |window, _cx| {
            let viewport = window.viewport_size();
            let preview_size =
                preview_image_box_size(&image, viewport.width * 0.72, viewport.height * 0.72);
            let overlay_motion = if closing {
                FadeDirection::Out
            } else {
                FadeDirection::In
            };
            let image_dims = image.size(0);
            let resolution_label = format!("{} × {}", image_dims.width.0, image_dims.height.0);
            let zoom_percent_label = format!("{:.0}%", zoom.scale * 100.0);
            fade(
                if closing {
                    "liora-preview-overlay-exit"
                } else {
                    "liora-preview-overlay-enter"
                },
                overlay_motion,
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(gpui::black().opacity(0.55))
                    // Scrolling outside the frame must not move the underlying page.
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .capture_key_down(|event, window, cx| {
                        // The close button is the only focus stop inside this preview.
                        if event.keystroke.key == "tab"
                            && !event.keystroke.modifiers.control
                            && !event.keystroke.modifiers.alt
                            && !event.keystroke.modifiers.platform
                            && !event.keystroke.modifiers.function
                        {
                            window.prevent_default();
                            cx.stop_propagation();
                        }
                    })
                    .when(close_on_escape, |s| {
                        s.on_action(|_: &PreviewClose, _, cx| {
                            close_active_preview(cx);
                        })
                    })
                    .when(close_on_click_outside, |s| {
                        s.on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                            close_active_preview(cx);
                            cx.stop_propagation();
                        })
                    })
                    .child(pop_in(
                        if closing {
                            "liora-preview-frame-exit"
                        } else {
                            "liora-preview-frame-enter"
                        },
                        div()
                            .w(preview_size.width)
                            .h(preview_size.height)
                            .rounded(px(theme.radius.lg))
                            .border_1()
                            .border_color(gpui::white().opacity(0.28))
                            .overflow_hidden()
                            .shadow(preview_image_frame_shadow())
                            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_scroll(move |event, window, cx| {
                                cx.stop_propagation();
                                let Some(active) = cx.try_global::<ActiveImagePreview>() else {
                                    return;
                                };
                                if active.closing
                                    || active.owner != window.window_handle()
                                    || active.image.is_none()
                                {
                                    return;
                                }
                                let viewport = window.viewport_size();
                                let fraction = |cursor: Pixels, size: Pixels, extent: Pixels| {
                                    (0.5 + (cursor - size / 2.).as_f32()
                                        / (extent - px(2.)).as_f32().max(1.))
                                    .clamp(0., 1.)
                                };
                                let anchor = gpui::point(
                                    fraction(event.position.x, viewport.width, preview_size.width),
                                    fraction(
                                        event.position.y,
                                        viewport.height,
                                        preview_size.height,
                                    ),
                                );
                                let delta =
                                    event.delta.pixel_delta(window.line_height(), viewport).y;
                                let mut next = active.zoom;
                                next.zoom_at(anchor, delta.as_f32());
                                if next != active.zoom {
                                    cx.global_mut::<ActiveImagePreview>().zoom = next;
                                    window.refresh();
                                }
                            })
                            // GPUI crops the original tile to the frame even at maximum zoom.
                            .child(if zoom.scale == 1. {
                                RasterImageElement {
                                    image,
                                    fit: ObjectFit::Contain,
                                    grayscale: false,
                                    radius: px(theme.radius.lg),
                                    round: false,
                                    round_options: ImageRoundOptions::without_square_crop(),
                                }
                                .into_any_element()
                            } else {
                                gpui::canvas(
                                    |_, _, _| (),
                                    move |frame, _, window, _| {
                                        let frame =
                                            ObjectFit::Contain.get_bounds(frame, image.size(0));
                                        let radii = gpui::Corners::all(px(theme.radius.lg))
                                            .clamp_radii_for_quad_size(frame.size);
                                        let _ = window.paint_image(
                                            frame,
                                            zoom.image_bounds(frame),
                                            radii,
                                            image,
                                            0,
                                            false,
                                        );
                                    },
                                )
                                .size_full()
                                .into_any_element()
                            }),
                    ))
                    // Keep the exit independent of image aspect ratio and frame clipping.
                    .child({
                        let button = Button::new("Close preview")
                            .id("liora-preview-close")
                            .icon_only(liora_icons_lucide::IconName::X)
                            .aria_label("Close preview")
                            .track_focus(&close_focus)
                            .on_click(|_, _, cx| close_active_preview(cx));
                        let corner = div()
                            .absolute()
                            .top(px(12.))
                            .right(px(12.))
                            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation()
                            });
                        #[cfg(test)]
                        let corner = corner.debug_selector(|| "preview-close".to_owned());
                        corner.child(button)
                    })
                    // Bottom floating Liquid Glass HUD bar for zoom controls, 1:1 reset, and resolution.
                    .child(
                        div()
                            .absolute()
                            .bottom(px(18.))
                            .left_0()
                            .right_0()
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation();
                                    })
                                    .child(
                                        Toolbar::new()
                                            .id("liora-preview-hud")
                                            .compact()
                                            .glass(true)
                                            .button(
                                                ToolbarButton::new("liora-preview-zoom-out")
                                                    .icon(liora_icons_lucide::IconName::ZoomOut)
                                                    .disabled(zoom.scale <= 1.0)
                                                    .on_click(|window, cx| {
                                                        if cx.has_global::<ActiveImagePreview>() {
                                                            cx.global_mut::<ActiveImagePreview>()
                                                                .zoom
                                                                .zoom_at(
                                                                    gpui::point(0.5, 0.5),
                                                                    -120.0,
                                                                );
                                                            window.refresh();
                                                        }
                                                    }),
                                            )
                                            .custom(
                                                div()
                                                    .px_1p5()
                                                    .text_size(px(theme.font_size.xs))
                                                    .text_color(theme.neutral.text_1)
                                                    .whitespace_nowrap()
                                                    .child(zoom_percent_label),
                                            )
                                            .button(
                                                ToolbarButton::new("liora-preview-zoom-in")
                                                    .icon(liora_icons_lucide::IconName::ZoomIn)
                                                    .disabled(zoom.scale >= 8.0)
                                                    .on_click(|window, cx| {
                                                        if cx.has_global::<ActiveImagePreview>() {
                                                            cx.global_mut::<ActiveImagePreview>()
                                                                .zoom
                                                                .zoom_at(
                                                                    gpui::point(0.5, 0.5),
                                                                    120.0,
                                                                );
                                                            window.refresh();
                                                        }
                                                    }),
                                            )
                                            .separator()
                                            .button(
                                                ToolbarButton::new("liora-preview-reset")
                                                    .icon(liora_icons_lucide::IconName::Maximize2)
                                                    .label("1:1")
                                                    .disabled(zoom.scale == 1.0)
                                                    .on_click(|window, cx| {
                                                        if cx.has_global::<ActiveImagePreview>() {
                                                            cx.global_mut::<ActiveImagePreview>()
                                                                .zoom
                                                                .reset();
                                                            window.refresh();
                                                        }
                                                    }),
                                            )
                                            .separator()
                                            .custom(
                                                div()
                                                    .px_1p5()
                                                    .text_size(px(theme.font_size.xs))
                                                    .text_color(theme.neutral.text_3)
                                                    .whitespace_nowrap()
                                                    .child(resolution_label),
                                            ),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
        },
        cx,
    );
}

fn close_active_preview_if_escape_enabled(cx: &mut App) {
    let Some(preview) = cx.try_global::<ActiveImagePreview>().filter(|preview| {
        preview.is_active()
            && cx
                .active_window()
                .is_none_or(|owner| preview.owner == owner)
    }) else {
        // An absent Preview must not hide lower-priority Escape bindings or raw key events.
        cx.propagate();
        return;
    };
    if preview.close_on_escape {
        close_active_preview(cx);
    }
}

fn close_active_preview(cx: &mut App) {
    let Some(preview) = cx.try_global::<ActiveImagePreview>() else {
        return;
    };
    if !preview.is_active() || preview.closing {
        return;
    }
    let focus = preview.close_focus.clone();
    let owner = preview.owner;
    cx.global_mut::<ActiveImagePreview>().closing = true;
    cx.refresh_windows();

    let executor = cx.background_executor().clone();
    cx.spawn(async move |cx| {
        executor.timer(preview_close_duration()).await;
        cx.update(|cx| {
            let Some(preview) = cx.try_global::<ActiveImagePreview>() else {
                return;
            };
            // A new preview can supersede a pending fade. Only finish our own dismissal.
            if !preview.closing || preview.close_focus != focus {
                return;
            }
            let preview = cx.global_mut::<ActiveImagePreview>();
            preview.image = None;
            preview.src = None;
            preview.closing = false;
            if let Some(previous) = preview.previous_focus.take() {
                let _ = cx.update_window(owner, |_, window, cx| {
                    if focus.is_focused(window)
                        && let Some(previous) = previous.upgrade()
                    {
                        window.focus(&previous, cx);
                    }
                });
            }
            cx.refresh_windows();
        });
    })
    .detach();
}

fn preview_close_duration() -> Duration {
    MotionDuration::Fast.as_duration()
}

fn preview_image_box_size(
    image: &RenderImage,
    max_width: Pixels,
    max_height: Pixels,
) -> Size<Pixels> {
    let image_size = image.size(0);
    let image_width = i32::from(image_size.width).max(1) as f32;
    let image_height = i32::from(image_size.height).max(1) as f32;
    let scale = (max_width.as_f32() / image_width).min(max_height.as_f32() / image_height);

    size(px(image_width * scale), px(image_height * scale))
}

fn preview_image_frame_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: gpui::black().opacity(0.48),
            offset: gpui::point(px(0.0), px(28.0)),
            blur_radius: px(64.0),
            spread_radius: px(4.0),
            inset: false,
        },
        BoxShadow {
            color: gpui::black().opacity(0.34),
            offset: gpui::point(px(0.0), px(10.0)),
            blur_radius: px(24.0),
            spread_radius: px(-2.0),
            inset: false,
        },
        BoxShadow {
            color: gpui::white().opacity(0.22),
            offset: gpui::point(px(0.0), px(-2.0)),
            blur_radius: px(8.0),
            spread_radius: px(-4.0),
            inset: false,
        },
    ]
}

impl RenderOnce for Preview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let src = self.src.clone();
        let preview_image = self.image.clone().or_else(|| {
            src.as_ref()
                .and_then(|source| load_render_image(source, window, cx))
        });
        let show_loading = self.show_loading;
        let loading_style = self.loading_style;
        let mut trigger = div()
            .relative()
            .cursor_pointer()
            .child(self.trigger.unwrap_or_else(|| div().into_any_element()))
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                let can_open = preview_image.is_some() || (show_loading && src.is_some());
                if can_open {
                    let owner = window.window_handle();
                    let reopen = cx
                        .try_global::<ActiveImagePreview>()
                        .filter(|active| active.owner == owner && active.is_active());
                    let previous_focus = reopen
                        .and_then(|active| active.previous_focus.clone())
                        .or_else(|| window.focused(cx).map(|focus| focus.downgrade()));
                    let focus = cx.focus_handle().tab_stop(true).tab_index(0);
                    window.focus(&focus, cx);
                    cx.set_global(ActiveImagePreview {
                        owner,
                        close_focus: focus,
                        previous_focus,
                        src: src.clone(),
                        image: preview_image.clone(),
                        zoom: PreviewZoom::default(),
                        closing: false,
                        close_on_click_outside: self.close_on_click_outside,
                        close_on_escape: self.close_on_escape,
                        show_loading,
                        loading_style,
                    });
                    cx.refresh_windows();
                }
                cx.stop_propagation();
            });

        if self.hover_effect {
            trigger = trigger.hover(|s| s.border_color(theme.primary.base).shadow_lg());
        }

        trigger
    }
}

impl IntoElement for Preview {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_render_image(width: u32, height: u32) -> Arc<RenderImage> {
        // Exercise the same frame validation as file-backed previews.
        crate::image::render_bgra(::image::RgbaImage::new(width, height)).unwrap()
    }
    struct PreviewFixture(PathBuf);

    impl gpui::Render for PreviewFixture {
        fn render(
            &mut self,
            _: &mut gpui::Window,
            _: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            Preview::local(self.0.clone()).child(
                div()
                    .debug_selector(|| "preview-trigger".into())
                    .w(px(120.0))
                    .h(px(80.0)),
            )
        }
    }

    #[test]
    fn empty_preview_propagates_escape_but_visible_preview_owns_its_policy() {
        for visible in [false, true] {
            for close_on_escape in [false, true] {
                let mut app = gpui::TestAppContext::single();
                let mut window = app.add_empty_window();
                window.update(|window, cx| {
                    Preview::register_key_bindings(cx);
                    cx.set_global(ActiveImagePreview {
                        owner: window.window_handle(),
                        close_focus: cx.focus_handle(),
                        previous_focus: None,
                        src: None,
                        image: visible.then(|| test_render_image(1, 1)),
                        zoom: PreviewZoom::default(),
                        closing: false,
                        close_on_click_outside: true,
                        close_on_escape,
                        show_loading: true,
                        loading_style: ImageLoadingStyle::Spinner,
                    });
                    let result = window.dispatch_event(
                        gpui::PlatformInput::KeyDown(gpui::KeyDownEvent {
                            keystroke: gpui::Keystroke::parse_with_os(
                                "escape",
                                cx.platform_info().os,
                            )
                            .unwrap(),
                            is_held: false,
                            prefer_character_input: false,
                        }),
                        cx,
                    );
                    assert_eq!(result.propagate, !visible);
                    assert_eq!(
                        cx.global::<ActiveImagePreview>().closing,
                        visible && close_on_escape
                    );
                });
                app.quit();
            }
        }
    }

    #[test]
    fn public_local_file_preview_opens_from_pointer_and_preserves_close_policy()
    -> Result<(), Box<dyn std::error::Error>> {
        const BYTES: &[u8] =
            b"qoif\0\0\0\x01\0\0\0\x01\x04\0\xff\x01\x02\x03\xff\0\0\0\0\0\0\0\x01";
        let path = std::env::temp_dir().join(format!("liora-preview-{}.qoi", std::process::id()));
        std::fs::write(&path, BYTES).unwrap();

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.open_window(gpui::size(px(320.0), px(240.0)), {
            let path = path.clone();
            move |_, _| PreviewFixture(path)
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        // Local files now share the background asset loader with Image.
        app.run_until_parked();
        window.update(|window, cx| window.draw(cx));
        let trigger = window
            .debug_bounds("preview-trigger")
            .ok_or("public Preview trigger must render")?;
        assert_eq!(trigger.size.width, px(120.0));
        assert_eq!(trigger.size.height, px(80.0));

        window.simulate_click(trigger.center(), gpui::Modifiers::none());
        window.update(|_, cx| -> Result<(), Box<dyn std::error::Error>> {
            let active = cx
                .try_global::<ActiveImagePreview>()
                .ok_or("pointer activation must publish active preview")?;
            assert!(active.image.is_some());
            assert!(active.close_on_click_outside);
            assert!(active.close_on_escape);
            Ok(())
        })?;
        std::fs::remove_file(path).unwrap();
        app.quit();
        Ok(())
    }

    #[test]
    fn controlled_preview_keeps_an_explicit_exit_and_returns_focus() {
        struct Page(FocusHandle, Arc<RenderImage>);
        impl gpui::Render for Page {
            fn render(
                &mut self,
                window: &mut Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                render_image_preview(window, cx);
                div()
                    .size_full()
                    .child(div().id("previous").track_focus(&self.0).h(px(30.)))
                    .child(
                        Preview::from_render_image(Some(self.1.clone()))
                            .close_on_escape(false)
                            .close_on_click_outside(false)
                            .child(div().debug_selector(|| "open-preview".into()).size(px(50.))),
                    )
                    .child(crate::PortalLayer)
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let previous = app.update(|cx| cx.focus_handle().tab_stop(true));
        let handle = app.add_window(|_, _| Page(previous.clone(), test_render_image(1, 20)));
        let mut view = gpui::VisualTestContext::from_window(handle.into(), &app);
        for method in ["enter", "space", "pointer", "owner close"] {
            view.update(|window, cx| {
                window.focus(&previous, cx);
                window.draw(cx);
            });
            let trigger = view.debug_bounds("open-preview").unwrap();
            view.simulate_click(trigger.center(), gpui::Modifiers::none());
            view.update(|window, cx| window.draw(cx));
            let exit = view.debug_bounds("preview-close").unwrap();
            view.simulate_click(gpui::point(px(5.), px(5.)), gpui::Modifiers::none());
            for key in ["escape", "tab", "shift-tab"] {
                view.simulate_keystrokes(key);
                view.update(|window, cx| {
                    let active = cx.global::<ActiveImagePreview>();
                    assert!(active.close_focus.is_focused(window), "{key}");
                    assert!(!active.closing);
                });
            }
            if method == "owner close" {
                view.update(|window, _| window.remove_window());
                app.update(|cx| assert!(!cx.has_global::<ActiveImagePreview>()));
                break;
            } else if method == "pointer" {
                view.simulate_click(exit.center(), gpui::Modifiers::none());
            } else {
                view.simulate_keystrokes(method);
            }
            view.update(|_, cx| assert!(cx.global::<ActiveImagePreview>().closing, "{method}"));
            view.advance_clock(Duration::from_secs(1));
            view.update(|window, cx| {
                window.draw(cx);
                assert!(cx.global::<ActiveImagePreview>().image.is_none());
                assert!(previous.is_focused(window), "{method}");
            });
        }
        app.quit();
    }

    #[test]
    fn embedded_preview_reuses_decoded_pixels_and_respects_source_changes() {
        const QOI: &[u8] = b"qoif\0\0\0\x01\0\0\0\x01\x04\0\xff\x01\x02\x03\xff\0\0\0\0\0\0\0\x01";
        let preview = Preview::embedded(QOI);
        let raster = load_embedded_render_image(QOI).unwrap();
        assert!(Arc::ptr_eq(preview.image.as_ref().unwrap(), &raster));
        // Switching to a remote or file source must discard the embedded raster.
        assert!(
            preview
                .src("https://example.invalid/test.png")
                .image
                .is_none()
        );
        assert!(Preview::embedded(QOI).file("other.png").image.is_none());
        assert!(Preview::embedded(b"invalid").image.is_none());
    }

    #[test]
    fn zoom_keeps_the_pointer_over_the_same_pixel_until_an_edge_is_reached() {
        let mut zoom = PreviewZoom::default();
        let anchor = gpui::point(0.25, 0.75);
        for width in [320., 480.] {
            let frame = gpui::Bounds::new(gpui::point(px(40.), px(15.)), size(px(width), px(200.)));
            zoom.zoom_at(anchor, 240.);
            let image = zoom.image_bounds(frame);
            assert_eq!(
                image.left() + image.size.width * anchor.x,
                frame.left() + frame.size.width * anchor.x
            );
            assert_eq!(
                image.top() + image.size.height * anchor.y,
                frame.top() + frame.size.height * anchor.y
            );
            zoom.zoom_at(anchor, -240.);
            assert_eq!(zoom.image_bounds(frame), frame);
        }
        zoom.zoom_at(anchor, 4800.);
        assert_eq!(zoom.scale, 8.);
        zoom.zoom_at(gpui::point(1., 0.), -4800.);
        assert_eq!(zoom, PreviewZoom::default());
    }

    #[test]
    fn repeated_zoom_and_dismiss_release_large_pixels_and_atlas_tiles() {
        struct Page(FocusHandle, Option<Arc<RenderImage>>);
        impl gpui::Render for Page {
            fn render(
                &mut self,
                window: &mut Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                render_image_preview(window, cx);
                div()
                    .size_full()
                    .child(div().id("before").track_focus(&self.0).h(px(24.)))
                    .child(
                        Preview::from_render_image(self.1.clone())
                            .child(div().debug_selector(|| "zoom-open".into()).size(px(40.))),
                    )
                    .child(crate::PortalLayer)
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let previous = app.update(|cx| cx.focus_handle().tab_stop(true));
        let handle = app.open_window(size(px(640.), px(480.)), |_, _| {
            Page(previous.clone(), None)
        });
        let mut view = gpui::VisualTestContext::from_window(handle.into(), &app);
        for _ in 0..100 {
            let image = test_render_image(1024, 768);
            let id = image.id;
            let weak = Arc::downgrade(&image);
            handle
                .update(&mut view, |page, window, cx| {
                    page.1 = Some(image);
                    window.focus(&previous, cx);
                    cx.notify();
                })
                .unwrap();
            view.update(|window, cx| window.draw(cx));
            let trigger = view.debug_bounds("zoom-open").unwrap();
            view.simulate_click(trigger.center(), gpui::Modifiers::none());
            // The open overlay must be the only remaining raster owner.
            handle
                .update(&mut view, |page, _, cx| {
                    page.1 = None;
                    cx.notify();
                })
                .unwrap();
            view.update(|window, cx| {
                window.draw(cx);
                assert_eq!(
                    cx.global::<ActiveImagePreview>().zoom,
                    PreviewZoom::default()
                );
                assert!(window.has_image_frame_atlas_entry(id, 0));
            });
            view.simulate_event(gpui::ScrollEvent {
                position: gpui::point(px(225.), px(270.)),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(240.))),
                ..Default::default()
            });
            view.update(|window, cx| {
                window.draw(cx);
                let zoom = cx.global::<ActiveImagePreview>().zoom;
                assert_eq!(zoom.scale, 2.);
                assert!(zoom.offset.x > -0.5 && zoom.offset.y < -0.5);
            });
            view.simulate_keystrokes("escape");
            view.advance_clock(Duration::from_secs(1));
            view.update(|window, cx| {
                window.draw(cx);
                assert!(previous.is_focused(window));
                assert!(weak.upgrade().is_none());
                assert!(!window.has_image_frame_atlas_entry(id, 0));
            });
        }
        app.quit();
    }

    #[test]
    fn preview_image_box_size_matches_contained_image_bounds() {
        let wide = test_render_image(400, 200);
        let wide_size = preview_image_box_size(&wide, px(300.0), px(300.0));
        assert_eq!(wide_size.width, px(300.0));
        assert_eq!(wide_size.height, px(150.0));

        let tall = test_render_image(200, 400);
        let tall_size = preview_image_box_size(&tall, px(300.0), px(300.0));
        assert_eq!(tall_size.width, px(150.0));
        assert_eq!(tall_size.height, px(300.0));
    }

    #[test]
    fn preview_frame_shadow_keeps_3d_border_depth() {
        let shadow = preview_image_frame_shadow();

        assert_eq!(shadow.len(), 3);
        assert_eq!(shadow[0].offset.y, px(28.0));
        assert_eq!(shadow[0].blur_radius, px(64.0));
        assert_eq!(shadow[1].offset.y, px(10.0));
        assert_eq!(shadow[2].offset.y, px(-2.0));
    }

    #[test]
    fn preview_loading_toggle_and_style_builders_roundtrip() {
        let default_preview = Preview::new("https://example.invalid/photo.jpg");
        assert!(default_preview.is_loading_enabled());
        assert_eq!(
            default_preview.current_loading_style(),
            ImageLoadingStyle::Spinner
        );

        let custom = Preview::new("https://example.invalid/photo.jpg")
            .loading(false)
            .loading_style(ImageLoadingStyle::Pulse);
        assert!(!custom.is_loading_enabled());
        assert_eq!(custom.current_loading_style(), ImageLoadingStyle::Pulse);
    }
}
