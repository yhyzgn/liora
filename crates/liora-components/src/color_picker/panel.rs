use super::{ColorPicker, hex_to_hsla, normalize_hue};
use crate::gpui_compat::element_id;
use gpui::{
    App, Bounds, Corners, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, MouseButton, Pixels, SharedString, Style, Window, div, fill, point, prelude::*, px,
    size,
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
                .child(sv_panel(format!("{}-sv", id), picker.clone()))
                .child(hue_bar(
                    format!("{}-hue", id),
                    theme.clone(),
                    picker.clone(),
                )),
        )
        .child(alpha_bar(
            format!("{}-alpha", id),
            theme.clone(),
            picker.clone(),
        ))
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
                            .on_mouse_down(MouseButton::Left, {
                                let picker = picker.clone();
                                move |_, window, cx| {
                                    picker.update(cx, |picker, cx| {
                                        picker.select_color_and_close(color.clone(), window, cx);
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

fn sv_panel(id: String, picker: gpui::Entity<ColorPicker>) -> impl IntoElement {
    let picker_for_click = picker.clone();
    let picker_for_drag = picker.clone();
    div()
        .id(element_id(id))
        .w(px(280.0))
        .h(px(180.0))
        .cursor_pointer()
        .overflow_hidden()
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            picker_for_click.update(cx, |picker, cx| {
                picker.select_sv_at(event.position, window, cx);
            });
            cx.stop_propagation();
        })
        .on_mouse_move(move |event, window, cx| {
            if event.pressed_button == Some(MouseButton::Left) {
                picker_for_drag.update(cx, |picker, cx| {
                    picker.select_sv_at(event.position, window, cx);
                });
                cx.stop_propagation();
            }
        })
        .child(ColorSurfaceElement {
            picker,
            kind: ColorSurfaceKind::SaturationValue,
        })
}

fn hue_bar(
    id: String,
    theme: liora_theme::Theme,
    picker: gpui::Entity<ColorPicker>,
) -> impl IntoElement {
    let picker_for_click = picker.clone();
    let picker_for_drag = picker.clone();
    div()
        .id(element_id(id))
        .w(px(14.0))
        .h(px(180.0))
        .rounded(px(4.0))
        .overflow_hidden()
        .border_1()
        .border_color(theme.neutral.border)
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            picker_for_click.update(cx, |picker, cx| picker.select_hue_at(event.position, cx));
            cx.stop_propagation();
        })
        .on_mouse_move(move |event, _, cx| {
            if event.pressed_button == Some(MouseButton::Left) {
                picker_for_drag.update(cx, |picker, cx| picker.select_hue_at(event.position, cx));
                cx.stop_propagation();
            }
        })
        .child(ColorSurfaceElement {
            picker,
            kind: ColorSurfaceKind::Hue,
        })
}

fn alpha_bar(
    id: String,
    theme: liora_theme::Theme,
    picker: gpui::Entity<ColorPicker>,
) -> impl IntoElement {
    let picker_for_click = picker.clone();
    let picker_for_drag = picker.clone();
    div()
        .id(element_id(id))
        .w_full()
        .h(px(14.0))
        .rounded(px(3.0))
        .overflow_hidden()
        .border_1()
        .border_color(theme.neutral.border)
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            picker_for_click.update(cx, |picker, cx| picker.select_alpha_at(event.position, cx));
            cx.stop_propagation();
        })
        .on_mouse_move(move |event, _, cx| {
            if event.pressed_button == Some(MouseButton::Left) {
                picker_for_drag.update(cx, |picker, cx| picker.select_alpha_at(event.position, cx));
                cx.stop_propagation();
            }
        })
        .child(ColorSurfaceElement {
            picker,
            kind: ColorSurfaceKind::Alpha,
        })
}

#[derive(Clone, Copy)]
enum ColorSurfaceKind {
    SaturationValue,
    Hue,
    Alpha,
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
