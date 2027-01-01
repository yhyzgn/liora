use super::{ColorPicker, hex_to_hsla, normalize_hue};
use crate::gpui_compat::element_id;
use gpui::{
    App, Bounds, Corners, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    MouseButton, Pixels, SharedString, Style, Window, div, fill, point, prelude::*, px, size,
};

pub(super) fn render_color_panel(
    id: SharedString,
    selected: SharedString,
    alpha: f32,
    presets: Vec<SharedString>,
    theme: liora_theme::Theme,
    picker: gpui::Entity<ColorPicker>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(element_id(format!("{}-panel", id)))
        .when(cfg!(test), |panel| {
            panel.debug_selector({
                let id = id.clone();
                move || format!("{id}-panel")
            })
        })
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .w(px(326.0))
        .p_3()
        .flex()
        .flex_col()
        .gap_3()
        .rounded(px(theme.radius.lg))
        .border_1()
        .border_color(theme.neutral.border)
        .bg(theme.neutral.card)
        .shadow_lg()
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    surface(
                        format!("{id}-sv"),
                        ColorSurfaceKind::SaturationValue,
                        picker.clone(),
                    )
                    .w(px(280.0))
                    .h(px(180.0)),
                )
                .child(
                    surface(format!("{id}-hue"), ColorSurfaceKind::Hue, picker.clone())
                        .w(px(14.0))
                        .h(px(180.0))
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(theme.neutral.border),
                ),
        )
        .child(
            surface(
                format!("{id}-alpha"),
                ColorSurfaceKind::Alpha,
                picker.clone(),
            )
            .w_full()
            .h(px(14.0))
            .rounded(px(3.0))
            .border_1()
            .border_color(theme.neutral.border),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(presets.into_iter().enumerate().map({
                    let picker = picker.clone();
                    let theme = theme.clone();
                    move |(index, color)| {
                        let hsla = hex_to_hsla(&color).unwrap_or(theme.primary.base);
                        div()
                            .id(element_id(format!("{}-preset-{}", id, index)))
                            .when(cfg!(test), |preset| {
                                preset.debug_selector({
                                    let id = id.clone();
                                    move || format!("{id}-preset-{index}")
                                })
                            })
                            .w(px(20.0))
                            .h(px(20.0))
                            .rounded(px(4.0))
                            .border_1()
                            .border_color(theme.neutral.border)
                            .bg(hsla)
                            .cursor_pointer()
                            .hover(|s| s.cursor_pointer().border_color(theme.primary.base))
                            .on_click({
                                let picker = picker.clone();
                                move |_, window, cx| {
                                    // A repeated preset still closes, after any change callback.
                                    ColorPicker::select_color(&picker, color.clone(), window, cx);
                                    picker.update(cx, |picker, cx| {
                                        picker.is_open = false;
                                        cx.notify();
                                    });
                                    cx.stop_propagation();
                                }
                            })
                    }
                })),
        )
        .child(
            div()
                .px_2()
                .py_1()
                .rounded(px(theme.radius.sm))
                .border_1()
                .border_color(theme.neutral.border)
                .text_xs()
                .font_family("monospace")
                .text_color(theme.neutral.text_1)
                .child(ColorPicker::rgba_display(&selected, alpha).unwrap_or(selected)),
        )
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum ColorSurfaceKind {
    SaturationValue,
    Hue,
    Alpha,
}

impl ColorSurfaceKind {
    fn select(
        self,
        picker: &gpui::Entity<ColorPicker>,
        position: gpui::Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        match self {
            Self::SaturationValue => {
                if let Some(color) = picker.read(cx).color_at(position) {
                    ColorPicker::select_color(picker, color, window, cx);
                }
            }
            Self::Hue => picker.update(cx, |picker, cx| picker.select_hue_at(position, cx)),
            Self::Alpha => picker.update(cx, |picker, cx| picker.select_alpha_at(position, cx)),
        }
    }
}

fn surface(
    id: String,
    kind: ColorSurfaceKind,
    picker: gpui::Entity<ColorPicker>,
) -> gpui::Stateful<gpui::Div> {
    let pressed = picker.clone();
    let dragged = picker.clone();
    div()
        .id(element_id(id))
        .cursor_pointer()
        .overflow_hidden()
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            pressed.update(cx, |picker, _| picker.active_surface = Some(kind));
            kind.select(&pressed, event.position, window, cx);
            cx.stop_propagation();
        })
        .on_mouse_move(move |event, window, cx| {
            // Crossing a surface from a preset or another channel cannot start a drag.
            if event.pressed_button == Some(MouseButton::Left)
                && dragged.read(cx).active_surface == Some(kind)
            {
                kind.select(&dragged, event.position, window, cx);
                cx.stop_propagation();
            }
        })
        .child(ColorSurfaceElement { picker, kind })
}

struct ColorSurfaceElement {
    picker: gpui::Entity<ColorPicker>,
    kind: ColorSurfaceKind,
}

impl Element for ColorSurfaceElement {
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
        match self.kind {
            ColorSurfaceKind::SaturationValue => {
                style.size.width = px(280.0).into();
                style.size.height = px(180.0).into();
            }
            ColorSurfaceKind::Hue => {
                style.size.width = px(14.0).into();
                style.size.height = px(180.0).into();
            }
            ColorSurfaceKind::Alpha => {
                style.size.width = gpui::relative(1.0).into();
                style.size.height = px(14.0).into();
            }
        }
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
    ) {
        self.picker.update(cx, |picker, _| match self.kind {
            ColorSurfaceKind::SaturationValue => picker.sv_bounds = Some(bounds),
            ColorSurfaceKind::Hue => picker.hue_bounds = Some(bounds),
            ColorSurfaceKind::Alpha => picker.alpha_bounds = Some(bounds),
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
        let (image, marker) = self.picker.update(cx, |picker, _| match self.kind {
            ColorSurfaceKind::SaturationValue => (picker.sv_render_image(), None),
            ColorSurfaceKind::Hue => (
                picker.hue_render_image(),
                Some((normalize_hue(picker.hue) / 360.0, false)),
            ),
            ColorSurfaceKind::Alpha => (
                picker.alpha_render_image(),
                Some((picker.alpha.clamp(0.0, 1.0), true)),
            ),
        });

        if let Err(error) =
            window.paint_image(bounds, bounds, Corners::all(px(0.0)), image, 0, false)
        {
            eprintln!("ColorPicker surface paint failed: {error}");
        }
        if let Some((ratio, horizontal)) = marker {
            paint_surface_marker(bounds, ratio, horizontal, window);
        }
    }
}

fn paint_surface_marker(bounds: Bounds<Pixels>, ratio: f32, horizontal: bool, window: &mut Window) {
    let ratio = ratio.clamp(0.0, 1.0);
    let marker_bounds = if horizontal {
        Bounds::new(
            point(bounds.left() + bounds.size.width * ratio, bounds.top()),
            size(px(1.0), bounds.size.height),
        )
    } else {
        Bounds::new(
            point(bounds.left(), bounds.top() + bounds.size.height * ratio),
            size(bounds.size.width, px(1.0)),
        )
    };
    window.paint_quad(fill(marker_bounds, gpui::white()));
}
