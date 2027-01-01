//! Sidebar module.
//!
//! This public module implements a reusable native GPUI sidebar shell for Liora
//! applications. The sidebar owns panel layout, width, collapse mode, header,
//! footer, and scroll behavior; navigation data and selection remain delegated to
//! components such as [`crate::Menu`].

use crate::{Space, Text};
use gpui::{
    AnyElement, App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, ViewElement as Component,
    Window, div, prelude::*, px,
};
use liora_core::{Config, stable_unique_id};

/// Side of the app shell where a [`Sidebar`] is rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarPosition {
    /// Renders the sidebar on the left side of the content area.
    #[default]
    Left,
    /// Renders the sidebar on the right side of the content area.
    Right,
}

/// Width/content policy used by a [`Sidebar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarCollapseMode {
    /// Uses the expanded width and renders all child content.
    #[default]
    Full,
    /// Uses the collapsed width while still rendering children for icon-only menus.
    IconsOnly,
    /// Hides the sidebar completely.
    Hidden,
}

/// Fluent native GPUI component for rendering app sidebars.
pub struct Sidebar {
    id: SharedString,
    position: SidebarPosition,
    collapse_mode: SidebarCollapseMode,
    expanded_width: Pixels,
    collapsed_width: Pixels,
    min_width: Pixels,
    max_width: Pixels,
    resizable: bool,
    scrollable: bool,
    show_border: bool,
    background: Option<Hsla>,
    border_color: Option<Hsla>,
    radius: Option<Pixels>,
    header_padding: Pixels,
    content_padding: Pixels,
    footer_padding: Pixels,
    gap: Pixels,
    logo: Option<AnyElement>,
    brand_title: Option<SharedString>,
    brand_subtitle: Option<SharedString>,
    brand_action: Option<AnyElement>,
    header: Option<AnyElement>,
    content: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

impl Sidebar {
    /// Creates a left, expanded, scrollable-ready sidebar with Liora defaults.
    pub fn new() -> Self {
        Self {
            id: "liora-sidebar".into(),
            position: SidebarPosition::Left,
            collapse_mode: SidebarCollapseMode::Full,
            expanded_width: px(280.0),
            collapsed_width: px(64.0),
            min_width: px(180.0),
            max_width: px(420.0),
            resizable: false,
            scrollable: false,
            show_border: true,
            background: None,
            border_color: None,
            radius: None,
            header_padding: px(0.0),
            content_padding: px(0.0),
            footer_padding: px(0.0),
            gap: px(0.0),
            logo: None,
            brand_title: None,
            brand_subtitle: None,
            brand_action: None,
            header: None,
            content: Vec::new(),
            footer: None,
        }
    }

    /// Assigns a stable element id used by GPUI state and automation tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Renders the sidebar on the left side.
    pub fn left(mut self) -> Self {
        self.position = SidebarPosition::Left;
        self
    }

    /// Renders the sidebar on the right side.
    pub fn right(mut self) -> Self {
        self.position = SidebarPosition::Right;
        self
    }

    /// Sets the sidebar position explicitly.
    pub fn position(mut self, position: SidebarPosition) -> Self {
        self.position = position;
        self
    }

    /// Sets the collapse mode explicitly.
    pub fn collapse_mode(mut self, mode: SidebarCollapseMode) -> Self {
        self.collapse_mode = mode;
        self
    }

    /// Sets the expanded width.
    pub fn expanded_width(mut self, width: impl Into<Pixels>) -> Self {
        self.expanded_width = width.into();
        self
    }

    /// Sets the expanded width from application-facing design units.
    pub fn expanded_width_units(self, width: f32) -> Self {
        self.expanded_width(px(width))
    }

    /// Sets the collapsed width.
    pub fn collapsed_width(mut self, width: impl Into<Pixels>) -> Self {
        self.collapsed_width = width.into();
        self
    }

    /// Sets the collapsed width from application-facing design units.
    pub fn collapsed_width_units(self, width: f32) -> Self {
        self.collapsed_width(px(width))
    }

    /// Sets the minimum width reserved for future resizable sidebars.
    pub fn min_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_width = width.into();
        self
    }

    /// Sets the minimum width from application-facing design units.
    pub fn min_width_units(self, width: f32) -> Self {
        self.min_width(px(width))
    }

    /// Sets the maximum width reserved for future resizable sidebars.
    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = width.into();
        self
    }

    /// Sets the maximum width from application-facing design units.
    pub fn max_width_units(self, width: f32) -> Self {
        self.max_width(px(width))
    }

    /// Marks the sidebar as resizable for API-forward compatibility.
    pub fn resizable(mut self) -> Self {
        self.resizable = true;
        self
    }

    /// Enables vertical scrolling for the content region.
    pub fn scrollable(mut self) -> Self {
        self.scrollable = true;
        self
    }

    /// Sets a convenient brand title for the top area.
    pub fn brand(mut self, title: impl Into<SharedString>) -> Self {
        self.brand_title = Some(title.into());
        self
    }

    /// Sets a convenient brand subtitle for the top area.
    pub fn brand_subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.brand_subtitle = Some(subtitle.into());
        self
    }

    /// Sets a logo element rendered before the brand title/subtitle.
    pub fn logo(mut self, logo: impl IntoElement) -> Self {
        self.logo = Some(logo.into_any_element());
        self
    }

    /// Sets an optional brand action rendered on the far side of the top area.
    pub fn brand_action(mut self, action: impl IntoElement) -> Self {
        self.brand_action = Some(action.into_any_element());
        self
    }

    /// Sets padding around the fixed header or generated brand area.
    pub fn header_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.header_padding = padding.into();
        self
    }

    /// Sets header padding from application-facing design units.
    pub fn header_padding_units(self, padding: f32) -> Self {
        self.header_padding(px(padding))
    }

    /// Sets padding around the scrollable content area.
    pub fn content_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.content_padding = padding.into();
        self
    }

    /// Sets content padding from application-facing design units.
    pub fn content_padding_units(self, padding: f32) -> Self {
        self.content_padding(px(padding))
    }

    /// Sets padding around the fixed footer area.
    pub fn footer_padding(mut self, padding: impl Into<Pixels>) -> Self {
        self.footer_padding = padding.into();
        self
    }

    /// Sets footer padding from application-facing design units.
    pub fn footer_padding_units(self, padding: f32) -> Self {
        self.footer_padding(px(padding))
    }

    /// Sets vertical spacing between the header, content, and footer slots.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into();
        self
    }

    /// Sets vertical spacing between slots from application-facing design units.
    pub fn gap_units(self, gap: f32) -> Self {
        self.gap(px(gap))
    }

    /// Overrides the sidebar background color.
    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    /// Overrides the sidebar border color.
    pub fn border_color(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Toggles the outer sidebar border.
    pub fn border(mut self, show: bool) -> Self {
        self.show_border = show;
        self
    }

    /// Sets the sidebar outer corner radius.
    pub fn rounded(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = Some(radius.into());
        self
    }

    /// Sets the sidebar outer corner radius from application-facing design units.
    pub fn rounded_units(self, radius: f32) -> Self {
        self.rounded(px(radius))
    }

    /// Sets the fixed header slot.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Adds a child to the scrollable content slot.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.content.push(child.into_any_element());
        self
    }

    /// Alias for [`Sidebar::child`] when treating the middle slot as content.
    pub fn content(self, child: impl IntoElement) -> Self {
        self.child(child)
    }

    /// Adds multiple children to the scrollable content slot.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.content
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Sets the fixed footer slot.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    fn current_width(&self) -> Pixels {
        match self.collapse_mode {
            SidebarCollapseMode::Full => self.expanded_width,
            SidebarCollapseMode::IconsOnly => self.collapsed_width,
            SidebarCollapseMode::Hidden => px(0.0),
        }
    }
}

impl Default for Sidebar {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let width = self.current_width();
        let hidden = matches!(self.collapse_mode, SidebarCollapseMode::Hidden);
        let right = matches!(self.position, SidebarPosition::Right);
        let content_id = stable_unique_id(self.id.clone(), "sidebar-content", window, cx);
        let background = self.background.unwrap_or(theme.neutral.card);
        let border_color = self.border_color.unwrap_or(theme.neutral.border);
        let header = self.header.or_else(|| {
            (self.logo.is_some() || self.brand_title.is_some() || self.brand_subtitle.is_some())
                .then(|| {
                    brand_header(
                        self.logo,
                        self.brand_title,
                        self.brand_subtitle,
                        self.brand_action,
                    )
                })
        });

        div()
            .id(self.id)
            .flex_none()
            .h_full()
            .min_h_0()
            .w(width)
            .when(!hidden, |s| {
                s.bg(background)
                    .when_some(self.radius, |s, radius| s.rounded(radius))
                    .when(self.show_border && !right, |s| {
                        s.border_r_1().border_color(border_color)
                    })
                    .when(self.show_border && right, |s| {
                        s.border_l_1().border_color(border_color)
                    })
            })
            .flex()
            .flex_col()
            .gap(self.gap)
            // Set display after flex so hidden children cannot paint or take focus.
            .when(hidden, |s| s.hidden())
            .child(
                div()
                    .flex_none()
                    .p(self.header_padding)
                    .when_some(header, |s, header| s.child(header)),
            )
            .child(
                div()
                    .id(content_id)
                    .flex_1()
                    .min_h_0()
                    .p(self.content_padding)
                    .when(self.scrollable, |s| s.overflow_y_scroll())
                    .children(self.content),
            )
            .child(
                div()
                    .flex_none()
                    .p(self.footer_padding)
                    .when_some(self.footer, |s, footer| s.child(footer)),
            )
    }
}

fn brand_header(
    logo: Option<AnyElement>,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    action: Option<AnyElement>,
) -> AnyElement {
    Space::new()
        .gap_sm()
        .shrink()
        .child(logo.unwrap_or_else(|| div().into_any_element()))
        .child(
            Space::new()
                .vertical()
                .gap_xs()
                .grow()
                .shrink()
                .when_some(title, |s, title| s.child(Text::new(title).bold().nowrap()))
                .when_some(subtitle, |s, subtitle| {
                    s.child(Text::new(subtitle).sm().nowrap())
                }),
        )
        .when_some(action, |s, action| s.child(action))
        .into_any_element()
}

impl IntoElement for Sidebar {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{FocusHandle, InteractiveElement, Modifiers, ParentElement, Render, Styled, point};

    #[test]
    fn sidebar_builder_tracks_layout_state() {
        let sidebar = Sidebar::new()
            .id("nav")
            .right()
            .collapse_mode(SidebarCollapseMode::IconsOnly)
            .expanded_width_units(300.0)
            .collapsed_width_units(72.0)
            .min_width_units(200.0)
            .max_width_units(480.0)
            .resizable()
            .scrollable()
            .header("header")
            .child("content")
            .footer("footer");

        assert_eq!(sidebar.id.as_ref(), "nav");
        assert_eq!(sidebar.position, SidebarPosition::Right);
        assert_eq!(sidebar.collapse_mode, SidebarCollapseMode::IconsOnly);
        assert_eq!(sidebar.current_width(), px(72.0));
        assert_eq!(sidebar.expanded_width, px(300.0));
        assert_eq!(sidebar.min_width, px(200.0));
        assert_eq!(sidebar.max_width, px(480.0));
        assert!(sidebar.resizable);
        assert!(sidebar.scrollable);
        assert!(sidebar.header.is_some());
        assert_eq!(sidebar.content.len(), 1);
        assert!(sidebar.footer.is_some());
    }

    #[test]
    fn sidebar_builder_tracks_brand_and_high_customization_options() {
        let sidebar = Sidebar::new()
            .brand("Liora")
            .brand_subtitle("Native GPUI")
            .logo("logo")
            .brand_action("action")
            .header_padding_units(14.0)
            .content_padding_units(10.0)
            .footer_padding_units(12.0)
            .gap_units(8.0)
            .background(gpui::transparent_black())
            .border_color(gpui::transparent_black())
            .border(false)
            .rounded_units(18.0)
            .content("secondary")
            .footer("footer");

        assert_eq!(sidebar.brand_title.as_deref(), Some("Liora"));
        assert_eq!(sidebar.brand_subtitle.as_deref(), Some("Native GPUI"));
        assert!(sidebar.logo.is_some());
        assert!(sidebar.brand_action.is_some());
        assert_eq!(sidebar.header_padding, px(14.0));
        assert_eq!(sidebar.content_padding, px(10.0));
        assert_eq!(sidebar.footer_padding, px(12.0));
        assert_eq!(sidebar.gap, px(8.0));
        assert!(sidebar.background.is_some());
        assert!(sidebar.border_color.is_some());
        assert!(!sidebar.show_border);
        assert_eq!(sidebar.radius, Some(px(18.0)));
        assert_eq!(sidebar.content.len(), 1);
        assert!(sidebar.footer.is_some());
    }

    #[test]
    fn sidebar_restores_scroll_and_host_selection_after_collapse() {
        struct Page {
            mode: SidebarCollapseMode,
            selection: Option<usize>,
            activations: usize,
            row: FocusHandle,
            before: FocusHandle,
            after: FocusHandle,
        }

        impl Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                // The host holds the selection and decides where focus goes when hiding navigation.
                div()
                    .flex()
                    .w(px(500.0))
                    .h(px(160.0))
                    .child(div().id("before").w(px(24.0)).track_focus(&self.before))
                    .child(
                        Sidebar::new()
                            .id("continuity-sidebar")
                            .collapse_mode(self.mode)
                            .scrollable()
                            .child(div().flex().flex_col().children((0..12).map(
                                |index: usize| {
                                    div()
                                        .id(index)
                                        .flex_none()
                                        .h(px(40.0))
                                        .when(index == 5, |row| {
                                            row.debug_selector(|| "continuity-row".to_owned())
                                                .track_focus(&self.row)
                                        })
                                        .on_click(cx.listener(move |page, _, _, cx| {
                                            page.selection = Some(index);
                                            page.activations += 1;
                                            cx.notify();
                                        }))
                                },
                            ))),
                    )
                    .child(div().id("after").w(px(24.0)).track_focus(&self.after))
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, cx| Page {
            mode: SidebarCollapseMode::Full,
            selection: None,
            activations: 0,
            row: cx.focus_handle().tab_stop(true),
            before: cx.focus_handle().tab_stop(true),
            after: cx.focus_handle().tab_stop(true),
        });
        let page = handle.entity(&app).unwrap();
        let mut visual = gpui::VisualTestContext::from_window(handle.into(), &app);
        visual.update(|window, cx| window.draw(cx));
        let initial = visual.debug_bounds("continuity-row").unwrap();
        visual.simulate_scroll(point(px(45.0), px(60.0)), point(px(0.0), px(-165.0)));
        visual.update(|window, cx| window.draw(cx));
        let scrolled = visual.debug_bounds("continuity-row").unwrap();
        assert!(scrolled.origin.y < initial.origin.y);
        visual.simulate_click(scrolled.center(), Modifiers::none());

        for mode in [
            SidebarCollapseMode::IconsOnly,
            SidebarCollapseMode::Full,
            SidebarCollapseMode::Hidden,
            SidebarCollapseMode::Full,
        ] {
            visual.update(|window, cx| {
                page.update(cx, |page, cx| {
                    page.mode = mode;
                    if mode == SidebarCollapseMode::Hidden {
                        page.before.focus(window, cx);
                    }
                    cx.notify();
                });
                window.draw(cx);
            });
            if mode == SidebarCollapseMode::Hidden {
                // Consecutive hidden frames must exclude the row from hit testing and Tab traversal.
                for _ in 0..3 {
                    visual.update(|window, cx| window.draw(cx));
                    assert!(visual.debug_bounds("continuity-row").is_none());
                }
                visual.simulate_click(scrolled.center(), Modifiers::none());
                visual.update(|window, cx| {
                    page.update(cx, |page, cx| {
                        page.before.focus(window, cx);
                        window.focus_next(cx);
                        assert!(page.after.is_focused(window));
                        window.focus_prev(cx);
                        assert!(page.before.is_focused(window));
                    });
                    window.draw(cx);
                });
            } else {
                assert_eq!(
                    visual.debug_bounds("continuity-row").unwrap().origin.y,
                    scrolled.origin.y
                );
                visual.update(|window, cx| {
                    page.update(cx, |page, cx| {
                        if page.before.is_focused(window) {
                            page.row.focus(window, cx);
                        }
                        assert!(page.row.is_focused(window));
                    });
                });
            }
            visual.update(|_, cx| {
                assert_eq!(page.read(cx).selection, Some(5));
                // A hidden click must not dispatch, even if it would reselect the same row.
                assert_eq!(page.read(cx).activations, 1);
            });
        }
        app.quit();
    }

    #[test]
    fn sidebar_collapse_modes_set_distinct_real_window_widths() {
        struct Page;
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().flex().children([
                    Sidebar::new()
                        .id("full")
                        .expanded_width(px(240.0))
                        .content_padding(px(0.0))
                        .child(
                            div()
                                .debug_selector(|| "sidebar-full".to_string())
                                .w_full()
                                .h(px(10.0)),
                        ),
                    Sidebar::new()
                        .id("icons")
                        .collapse_mode(SidebarCollapseMode::IconsOnly)
                        .collapsed_width(px(56.0))
                        .content_padding(px(0.0))
                        .child(
                            div()
                                .debug_selector(|| "sidebar-icons".to_string())
                                .w_full()
                                .h(px(10.0)),
                        ),
                    Sidebar::new()
                        .id("hidden")
                        .collapse_mode(SidebarCollapseMode::Hidden)
                        .content_padding(px(0.0))
                        .child(
                            div()
                                .debug_selector(|| "sidebar-hidden".to_string())
                                .w_full()
                                .h(px(10.0)),
                        ),
                ])
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let handle = app.add_window(|_, _| Page);
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        let full = window
            .debug_bounds("sidebar-full")
            .expect("expanded Sidebar content should be laid out");
        let icons = window
            .debug_bounds("sidebar-icons")
            .expect("icon-only Sidebar content should be laid out");
        assert_eq!(full.size.width, px(239.0));
        assert_eq!(icons.size.width, px(55.0));
        // Hidden content must not participate in layout or receive pointer events.
        assert!(window.debug_bounds("sidebar-hidden").is_none());
        app.quit();
    }
}
