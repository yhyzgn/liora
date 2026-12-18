//! Container module.
//!
//! This public module implements the Liora application shell layout with header, aside, main, footer, and overlay slots. It keeps the reusable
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
    AnyElement, App, IntoElement, Pixels, RenderOnce, ViewElement as Component, Window, prelude::*,
    px,
};
use liora_core::stable_unique_id;

/// Fluent native GPUI component for rendering Liora container.
pub struct Container {
    header: Option<AnyElement>,
    aside: Option<AnyElement>,
    aside_right: bool,
    footer: Option<AnyElement>,
    main: Vec<AnyElement>,
    overlays: Vec<AnyElement>,
    header_height: Option<Pixels>,
    footer_height: Pixels,
    aside_width: Pixels,
    aside_passthrough: bool,
    aside_scroll: bool,
    main_scroll: bool,
    main_padding: Option<Pixels>,
}

impl Container {
    /// Creates `Container` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            header: None,
            aside: None,
            aside_right: false,
            footer: None,
            main: vec![],
            overlays: vec![],
            header_height: Some(px(48.0)),
            footer_height: px(48.0),
            aside_width: px(200.0),
            aside_passthrough: false,
            aside_scroll: false,
            main_scroll: false,
            main_padding: None,
        }
    }

    /// Sets the header value used by the component.
    pub fn header(mut self, el: impl IntoElement) -> Self {
        self.header = Some(el.into_any_element());
        self
    }
    /// Sets the aside value used by the component.
    pub fn aside(mut self, el: impl IntoElement) -> Self {
        self.aside = Some(el.into_any_element());
        self
    }
    /// Sets the aside right value used by the component.
    pub fn aside_right(mut self) -> Self {
        self.aside_right = true;
        self
    }
    /// Sets the footer value used by the component.
    pub fn footer(mut self, el: impl IntoElement) -> Self {
        self.footer = Some(el.into_any_element());
        self
    }
    /// Adds a child element to the component body.
    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.main.push(el.into_any_element());
        self
    }
    /// Uses overlay chart rendering where series share the same baseline.
    pub fn overlay(mut self, el: impl IntoElement) -> Self {
        self.overlays.push(el.into_any_element());
        self
    }

    /// Sets a fixed header height, replacing content-driven sizing.
    pub fn header_height(mut self, height: impl Into<Pixels>) -> Self {
        self.header_height = Some(height.into());
        self
    }

    /// Applies the predefined header height lg sizing preset.
    pub fn header_height_lg(self) -> Self {
        self.header_height(px(84.0))
    }

    /// Sizes the header to its content, including wrapped rows.
    pub fn header_height_auto(mut self) -> Self {
        self.header_height = None;
        self
    }

    /// Sets the footer height value used by the component.
    pub fn footer_height(mut self, height: impl Into<Pixels>) -> Self {
        self.footer_height = height.into();
        self
    }

    /// Sets the aside width value used by the component.
    pub fn aside_width(mut self, width: impl Into<Pixels>) -> Self {
        self.aside_width = width.into();
        self
    }

    /// Applies the predefined aside width lg sizing preset.
    pub fn aside_width_lg(self) -> Self {
        self.aside_width(px(280.0))
    }

    /// Lets the aside child own its width, border, and scroll shell.
    ///
    /// Use this when the aside child is a self-sizing shell component such as
    /// [`crate::Sidebar`]. Without passthrough, `Container` wraps the aside in
    /// its own fixed-width panel for simple inline aside content.
    pub fn aside_passthrough(mut self) -> Self {
        self.aside_passthrough = true;
        self
    }

    /// Sets the aside scroll value used by the component.
    pub fn aside_scroll(mut self) -> Self {
        self.aside_scroll = true;
        self
    }

    /// Sets the main scroll value used by the component.
    pub fn main_scroll(mut self) -> Self {
        self.main_scroll = true;
        self
    }

    /// Sets the main padding value used by the component.
    pub fn main_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.main_padding = Some(padding.into());
        self
    }

    /// Applies the predefined main padding xl sizing preset.
    pub fn main_padding_xl(self) -> Self {
        self.main_padding(px(32.0))
    }
}

impl RenderOnce for Container {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let aside_id = stable_unique_id("container-aside-scroll", "aside", window, cx);
        let main_id = stable_unique_id("container-main-scroll", "main", window, cx);
        let config = cx.global::<liora_core::Config>();
        let theme = config.theme.clone();
        let ui_weight = liora_core::ui_font_weight(cx);
        let ui_family = liora_core::ui_font_family(cx);
        let aside_right = self.aside_right;
        let main_children = self.main;
        let overlays = self.overlays;
        let aside_width = self.aside_width;
        let aside_passthrough = self.aside_passthrough;
        let aside_scroll = self.aside_scroll;
        let main_scroll = self.main_scroll;
        let main_padding = self.main_padding;

        let mut page = gpui::div()
            .flex()
            .flex_col()
            .size_full()
            .relative()
            .bg(theme.neutral.body);

        if let Some(family) = ui_family {
            page = page.font_family(family);
        }
        if let Some(weight) = ui_weight {
            page = page.font_weight(weight);
        }

        // Header
        if let Some(h) = self.header {
            page = page.child(
                gpui::div()
                    .flex_none()
                    .when_some(self.header_height, |header, height| header.h(height))
                    .w_full()
                    .border_b_1()
                    .border_color(theme.neutral.border)
                    .px(px(16.0))
                    .flex()
                    .items_center()
                    .child(h),
            );
        }

        // Body: aside + main
        let main = gpui::div()
            .flex_1()
            .min_w(px(0.0))
            .min_h_0()
            .flex()
            .flex_col()
            .h_full()
            .id(main_id)
            .when(main_scroll, |s| s.overflow_y_scroll())
            .when_some(main_padding, |s, padding| s.p(padding))
            .children(main_children);

        let mut body = gpui::div().flex().flex_1().min_h_0().flex_row();
        if let Some(a) = self.aside {
            let aside_el = if aside_passthrough {
                a
            } else {
                gpui::div()
                    .flex_none()
                    .w(aside_width)
                    .h_full()
                    .min_h_0()
                    .border_r_1()
                    .border_color(theme.neutral.border)
                    .id(aside_id)
                    .when(aside_scroll, |s| s.overflow_y_scroll())
                    .child(a)
                    .into_any_element()
            };
            if aside_right {
                body = body.child(main);
                body = body.child(aside_el);
            } else {
                body = body.child(aside_el);
                body = body.child(main);
            }
        } else {
            body = body.child(main);
        }
        page = page.child(body);

        // Footer
        if let Some(f) = self.footer {
            page = page.child(
                gpui::div()
                    .flex_none()
                    .h(self.footer_height)
                    .w_full()
                    .border_t_1()
                    .border_color(theme.neutral.border)
                    .px(px(16.0))
                    .flex()
                    .items_center()
                    .child(f),
            );
        }

        page.children(overlays)
    }
}

impl IntoElement for Container {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct WidthProbe(std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<Pixels>>>>);

    impl gpui::Render for WidthProbe {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let measured = self.0.clone();
            gpui::div().w(px(300.0)).h(px(160.0)).child(
                Container::new()
                    .aside_width(px(80.0))
                    .aside(gpui::div())
                    .main_scroll()
                    .child(gpui::div().w(px(600.0)).h(px(20.0)))
                    .child(
                        gpui::canvas(
                            move |bounds, _, _| measured.set(Some(bounds)),
                            |_, _, _, _| {},
                        )
                        .w_full()
                        .h(px(20.0)),
                    ),
            )
        }
    }

    #[gpui::test]
    fn main_viewport_stays_beside_aside_with_wide_content(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), String> {
        let observed = std::rc::Rc::new(std::cell::Cell::new(None));
        cx.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let measured = observed.clone();
        let handle = cx.add_window(move |_, _| WidthProbe(measured));
        cx.update_window(handle.into(), |_, window, cx| window.draw(cx).clear(cx))
            .map_err(|error| error.to_string())?;
        let bounds = observed.get().ok_or("main content was not measured")?;
        assert_eq!(bounds.left(), px(80.0));
        assert_eq!(bounds.right(), px(300.0));
        Ok(())
    }

    #[gpui::test]
    fn aside_right_places_panel_after_main_in_measured_layout(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), String> {
        use std::{cell::Cell, rc::Rc};

        struct RightAsideProbe {
            aside: Rc<Cell<Option<gpui::Bounds<Pixels>>>>,
            main: Rc<Cell<Option<gpui::Bounds<Pixels>>>>,
        }

        impl gpui::Render for RightAsideProbe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let aside = self.aside.clone();
                let main = self.main.clone();
                gpui::div().w(px(300.0)).h(px(160.0)).child(
                    Container::new()
                        .aside_width(px(80.0))
                        .aside_right()
                        .aside(
                            gpui::canvas(
                                move |bounds, _, _| aside.set(Some(bounds)),
                                |_, _, _, _| {},
                            )
                            .w_full()
                            .h(px(20.0)),
                        )
                        .child(
                            gpui::canvas(
                                move |bounds, _, _| main.set(Some(bounds)),
                                |_, _, _, _| {},
                            )
                            .w_full()
                            .h(px(20.0)),
                        ),
                )
            }
        }

        cx.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        let aside = Rc::new(Cell::new(None));
        let main = Rc::new(Cell::new(None));
        let probe = RightAsideProbe {
            aside: aside.clone(),
            main: main.clone(),
        };
        let handle = cx.add_window(move |_, _| probe);
        cx.update_window(handle.into(), |_, window, cx| window.draw(cx).clear(cx))
            .map_err(|error| error.to_string())?;

        let aside = aside.get().ok_or("aside content was not measured")?;
        let main = main.get().ok_or("main content was not measured")?;
        assert_eq!(main.left(), px(0.0));
        assert_eq!(main.right(), aside.left());
        assert!(
            (px(299.0)..=px(300.0)).contains(&aside.right()),
            "aside content should end within 1px of the container edge"
        );
        Ok(())
    }

    #[gpui::test]
    fn wrapped_header_resizes_without_overlapping_body(
        cx: &mut gpui::TestAppContext,
    ) -> Result<(), String> {
        use std::{cell::Cell, rc::Rc};

        struct HeaderProbe {
            auto: bool,
            last_row: Rc<Cell<Option<gpui::Bounds<Pixels>>>>,
            body: Rc<Cell<Option<gpui::Bounds<Pixels>>>>,
        }

        impl gpui::Render for HeaderProbe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let last_row = self.last_row.clone();
                let body = self.body.clone();
                let container = Container::new().header(
                    gpui::div()
                        .w_full()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(gpui::div().w(px(90.0)).h(px(32.0)))
                        .child(gpui::div().w(px(90.0)).h(px(32.0)))
                        .child(
                            gpui::canvas(
                                move |bounds, _, _| last_row.set(Some(bounds)),
                                |_, _, _, _| {},
                            )
                            .w(px(90.0))
                            .h(px(32.0)),
                        ),
                );
                let container = if self.auto {
                    container.header_height_lg().header_height_auto()
                } else {
                    container
                };
                container.child(
                    gpui::canvas(move |bounds, _, _| body.set(Some(bounds)), |_, _, _, _| {})
                        .w_full()
                        .h(px(20.0)),
                )
            }
        }

        cx.update(|cx| liora_core::init_liora(cx, liora_theme::Theme::light()));
        for auto in [false, true] {
            let last_row = Rc::new(Cell::new(None));
            let body = Rc::new(Cell::new(None));
            let probe = HeaderProbe {
                auto,
                last_row: last_row.clone(),
                body: body.clone(),
            };
            let handle = cx.add_window(move |_, _| probe);
            let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
            let mut tops = [px(0.0); 3];
            for (top, width) in tops.iter_mut().zip([240.0, 360.0, 240.0]) {
                window.simulate_resize(gpui::size(px(width), px(240.0)));
                window.update(|window, cx| window.draw(cx).clear(cx));
                let body = body.get().ok_or("body content was not measured")?;
                let last_row = last_row.get().ok_or("last header row was not measured")?;
                if auto {
                    assert!(
                        body.top() >= last_row.bottom(),
                        "wrapped header overlaps body"
                    );
                } else {
                    assert_eq!(
                        body.top(),
                        px(48.0),
                        "default fixed header must remain unchanged"
                    );
                }
                assert!(body.bottom() <= px(240.0));
                *top = body.top();
            }
            if auto {
                assert!(
                    tops[0] > tops[1],
                    "header must shrink when rows fit side by side"
                );
                assert_eq!(
                    tops[0], tops[2],
                    "narrowing again must restore the wrapped height"
                );
            }
            window.update(|window, _| window.remove_window());
        }
        Ok(())
    }

    #[test]
    fn container_shell_helpers_track_layout_state() {
        let container = Container::new()
            .header_height_lg()
            .aside_width_lg()
            .aside_scroll()
            .main_scroll()
            .main_padding_xl()
            .overlay("portal");

        assert_eq!(container.aside_width, px(280.0));
        assert!(container.aside_scroll);
        assert!(container.main_scroll);
        assert_eq!(container.main_padding, Some(px(32.0)));
        assert_eq!(container.overlays.len(), 1);
    }

    #[test]
    fn container_supports_passthrough_aside_for_self_sizing_shell_components() {
        let container = Container::new().aside_passthrough();

        assert!(container.aside_passthrough);
    }

    #[test]
    fn container_scroll_regions_use_distinct_stable_id_keys() {
        let production = include_str!("container.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();

        assert!(
            production.contains(r#"stable_unique_id("container-aside-scroll""#),
            "aside scroll region needs its own stable key"
        );
        assert!(
            production.contains(r#"stable_unique_id("container-main-scroll""#),
            "main scroll region needs its own stable key"
        );
        assert!(
            !production.contains(r#"stable_unique_id("container", "aside""#),
            "aside/main scroll regions must not share the same keyed state"
        );
    }

    #[test]
    fn container_scroll_regions_are_height_constrained() {
        let production = include_str!("container.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        let main_region = production
            .split("let main = gpui::div()")
            .nth(1)
            .and_then(|part| part.split("let mut body = gpui::div()").next())
            .expect("Container main region should exist");
        let aside_region = production
            .split("} else {")
            .nth(1)
            .and_then(|part| part.split("};").next())
            .expect("Container wrapped aside region should exist");
        let passthrough_region = production
            .split("let aside_el = if aside_passthrough {")
            .nth(1)
            .and_then(|part| part.split("} else {").next())
            .expect("Container passthrough aside branch should exist");

        assert!(
            main_region.contains(".flex_1()")
                && main_region.contains(".min_h_0()")
                && main_region.contains(".h_full()")
                && main_region.contains(".when(main_scroll, |s| s.overflow_y_scroll())"),
            "main scroll region needs h_full before overflow_y_scroll so it forms a bounded viewport"
        );
        assert!(
            aside_region.contains(".h_full()")
                && aside_region.contains(".min_h_0()")
                && aside_region.contains(".when(aside_scroll, |s| s.overflow_y_scroll())"),
            "wrapped aside scroll region needs min_h_0 with h_full so it forms a bounded viewport"
        );
        assert!(
            passthrough_region.contains("a") && !passthrough_region.contains(".w(aside_width)"),
            "passthrough aside must let self-sizing children such as Sidebar own their width"
        );
    }
}
