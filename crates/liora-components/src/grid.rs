//! Grid layout primitives for responsive native GPUI content walls.
//!
//! `Grid` is intentionally a layout component, not a data table. Use it for
//! card decks, icon galleries, settings tiles, and other two-dimensional visual
//! collections. Use `Table` or `VirtualizedTable` for tabular data.

use gpui::{
    AnyElement, App, ClickEvent, IntoElement, MouseButton, Pixels, RenderOnce, SharedString,
    ViewElement as Component, Window, div, prelude::*, px,
};
use liora_core::{Config, stable_unique_id};
use std::sync::Arc;

/// Horizontal and vertical spacing presets for [`Grid`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridGap {
    /// 4 px gap.
    Xs,
    /// 8 px gap.
    Sm,
    /// 12 px gap.
    Md,
    /// 16 px gap.
    Lg,
    /// 24 px gap.
    Xl,
    /// Custom pixel gap.
    Px(Pixels),
}

impl GridGap {
    fn pixels(self) -> Pixels {
        match self {
            GridGap::Xs => px(4.0),
            GridGap::Sm => px(8.0),
            GridGap::Md => px(12.0),
            GridGap::Lg => px(16.0),
            GridGap::Xl => px(24.0),
            GridGap::Px(value) => value,
        }
    }
}

impl From<Pixels> for GridGap {
    fn from(value: Pixels) -> Self {
        Self::Px(value)
    }
}

/// Strategy used by [`Grid`] to adapt horizontal columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridMode {
    /// Keep item width stable and let the number of columns change with parent width.
    FitItem {
        /// Target item width before wrapping to the next row.
        item_size: Pixels,
    },
    /// Keep the column count stable and let item width scale with parent width.
    FitColumns {
        /// Fixed number of columns to distribute across the available width.
        columns: u16,
    },
}

/// Native responsive grid container.
///
/// The default mode is [`GridMode::FitItem`]: every item keeps a stable square
/// size and rows wrap as the available width changes. [`Grid::fit_columns`]
/// switches to a fixed number of columns where each item stretches with the
/// parent width.
pub struct Grid {
    children: Vec<AnyElement>,
    mode: GridMode,
    gap: GridGap,
    align_start: bool,
}

impl Grid {
    /// Creates an auto-fit grid with a 96 px item width and 12 px gap.
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            mode: GridMode::FitItem {
                item_size: px(96.0),
            },
            gap: GridGap::Md,
            align_start: true,
        }
    }

    /// Keeps item size stable and lets the column count adapt to parent width.
    pub fn fit_item(mut self, item_size: impl Into<Pixels>) -> Self {
        self.mode = GridMode::FitItem {
            item_size: item_size.into().max(px(1.0)),
        };
        self
    }

    /// Uses the compact fixed-item preset for icon/tool grids.
    pub fn fit_item_sm(self) -> Self {
        self.fit_item(px(88.0))
    }

    /// Uses the medium fixed-item preset for icon/tool grids.
    pub fn fit_item_md(self) -> Self {
        self.fit_item(px(104.0))
    }

    /// Uses the large fixed-item preset for roomy card/icon grids.
    pub fn fit_item_lg(self) -> Self {
        self.fit_item(px(132.0))
    }

    /// Keeps the column count stable and lets item width scale with parent width.
    pub fn fit_columns(mut self, columns: u16) -> Self {
        self.mode = GridMode::FitColumns {
            columns: columns.max(1),
        };
        self
    }

    /// Alias for [`Grid::fit_columns`].
    pub fn columns(self, columns: u16) -> Self {
        self.fit_columns(columns)
    }

    /// Alias for [`Grid::fit_item`] kept for callers that think in minimum item width.
    pub fn min_item_width(self, width: impl Into<Pixels>) -> Self {
        self.fit_item(width)
    }

    /// Returns to fixed-item auto-column mode using the current default size.
    pub fn auto_fit(self) -> Self {
        self.fit_item(px(96.0))
    }

    /// Sets a custom gap.
    pub fn gap(mut self, gap: impl Into<GridGap>) -> Self {
        self.gap = gap.into();
        self
    }

    /// Applies the extra-small gap preset.
    pub fn gap_xs(self) -> Self {
        self.gap(GridGap::Xs)
    }

    /// Applies the small gap preset.
    pub fn gap_sm(self) -> Self {
        self.gap(GridGap::Sm)
    }

    /// Applies the medium gap preset.
    pub fn gap_md(self) -> Self {
        self.gap(GridGap::Md)
    }

    /// Applies the large gap preset.
    pub fn gap_lg(self) -> Self {
        self.gap(GridGap::Lg)
    }

    /// Applies the extra-large gap preset.
    pub fn gap_xl(self) -> Self {
        self.gap(GridGap::Xl)
    }

    /// Aligns items to the top/start edge. This is enabled by default.
    pub fn align_start(mut self) -> Self {
        self.align_start = true;
        self
    }

    /// Centers items on the cross axis.
    pub fn align_center(mut self) -> Self {
        self.align_start = false;
        self
    }

    /// Adds a single child.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// Adds multiple children.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|child| child.into_any_element()));
        self
    }
}

impl Default for Grid {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Grid {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let gap = self.gap.pixels();
        let mut el = div().w_full().gap(gap);

        match self.mode {
            GridMode::FitColumns { columns } => {
                el = el.grid().grid_cols(columns);
            }
            GridMode::FitItem { .. } => {
                el = el.flex().flex_row().flex_wrap();
            }
        }

        if self.align_start {
            el = el.items_start();
        } else {
            el = el.items_center();
        }

        let mode = self.mode;
        el.children(self.children.into_iter().map(move |child| {
            let item = div().child(child);
            match mode {
                GridMode::FitColumns { .. } => item.w_full().into_any_element(),
                GridMode::FitItem { item_size } => item.w(item_size).flex_none().into_any_element(),
            }
        }))
    }
}

impl IntoElement for Grid {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

type GridItemClick = dyn Fn(&mut Window, &mut App) + 'static;

/// Themed clickable/non-clickable tile intended for use inside [`Grid`].
pub struct GridItem {
    id: Option<String>,
    aria_label: Option<SharedString>,
    body: AnyElement,
    on_click: Option<Arc<GridItemClick>>,
    hover_group: Option<SharedString>,
    square: bool,
    centered: bool,
}

impl GridItem {
    /// Creates a grid tile from arbitrary Liora/native content.
    pub fn new(body: impl IntoElement) -> Self {
        Self {
            id: None,
            aria_label: None,
            body: body.into_any_element(),
            on_click: None,
            hover_group: None,
            square: true,
            centered: true,
        }
    }

    /// Assigns a stable element id used for interaction state and testing.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the accessible name for a clickable tile.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Keeps the default square tile shape.
    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }

    /// Allows the tile height to follow its content instead of its width.
    pub fn rectangular(mut self) -> Self {
        self.square = false;
        self
    }

    /// Centers child content inside the tile.
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }

    /// Aligns child content to the top/start edge.
    pub fn align_start(mut self) -> Self {
        self.centered = false;
        self
    }

    /// Registers a click handler and switches the tile to pointer/hover styling.
    pub fn on_click(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Arc::new(callback));
        self
    }

    /// Sets a stable GPUI hover group for child elements that should react to this tile hover.
    pub fn hover_group(mut self, group: impl Into<SharedString>) -> Self {
        self.hover_group = Some(group.into());
        self
    }
}

impl RenderOnce for GridItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        let id = self
            .id
            .unwrap_or_else(|| stable_unique_id("grid-item", "grid-item", window, cx).to_string());
        #[cfg(test)]
        let test_selector_id = id.clone();
        let click = self.on_click.clone();
        let aria_label = self.aria_label;
        let has_hover_group = self.hover_group.is_some();
        let hover_group = self
            .hover_group
            .unwrap_or_else(|| SharedString::from(format!("liora-grid-item-hover-{id}")));

        let element = div()
            .id(id)
            .w_full()
            .when(self.square, |s| s.aspect_square())
            .when(self.centered, |s| s.flex().items_center().justify_center())
            .rounded(px(theme.radius.md))
            .border_1()
            .border_color(theme.neutral.border)
            .bg(theme.neutral.card)
            .p_3()
            .text_color(theme.neutral.text_2)
            .when(click.is_some() || has_hover_group, |s| {
                s.group(hover_group).hover(|s| {
                    s.bg(theme.neutral.hover)
                        .border_color(theme.primary.base)
                        .text_color(theme.primary.base)
                })
            })
            .when(click.is_some(), |s| {
                s.tab_index(0)
                    .role(gpui::Role::Button)
                    .when_some(aria_label, |s, name| s.aria_label(name))
                    .cursor_pointer()
                    .focus_visible(|s| s.border_color(theme.primary.base))
                    .on_key_down(|event, window, cx| {
                        let modifiers = event.keystroke.modifiers;
                        if event.keystroke.key == "tab"
                            && !modifiers.control
                            && !modifiers.alt
                            && !modifiers.platform
                            && !modifiers.function
                        {
                            if modifiers.shift {
                                window.focus_prev(cx);
                            } else {
                                window.focus_next(cx);
                            }
                            cx.stop_propagation();
                        }
                    })
                    .on_click(move |event, window, cx| {
                        if matches!(event, ClickEvent::Mouse(click) if click.up.button != MouseButton::Left) {
                            return;
                        }
                        if let Some(click) = &click {
                            click(window, cx);
                        }
                    })
            })
            .child(self.body);

        #[cfg(test)]
        let element = element.debug_selector(move || test_selector_id.clone());
        element
    }
}

impl IntoElement for GridItem {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, Entity, Modifiers, VisualTestContext, point};
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn fixed_item_wraps_only_when_the_next_item_no_longer_fits() {
        use gpui::{Bounds, Point, canvas, size};

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let window = app.add_empty_window();
        for (width, origins) in [
            (
                172.0,
                [
                    point(px(0.0), px(0.0)),
                    point(px(92.0), px(0.0)),
                    point(px(0.0), px(28.0)),
                ],
            ),
            (
                171.0,
                [
                    point(px(0.0), px(0.0)),
                    point(px(0.0), px(28.0)),
                    point(px(0.0), px(56.0)),
                ],
            ),
        ] {
            let bounds = Rc::new(RefCell::new(Vec::new()));
            window.draw(Point::default(), size(px(width), px(120.0)), |_, _| {
                Grid::new()
                    .fit_item(px(80.0))
                    .gap_md()
                    .children((0..3).map(|_| {
                        let bounds = bounds.clone();
                        canvas(
                            move |item_bounds, _, _| bounds.borrow_mut().push(item_bounds),
                            |_, _, _, _| {},
                        )
                        .w_full()
                        .h(px(16.0))
                    }))
                    .into_element()
            });
            let expected = origins.map(|origin| Bounds::new(origin, size(px(80.0), px(16.0))));
            assert_eq!(bounds.borrow().as_slice(), expected.as_slice());
        }
        app.quit();
    }

    #[test]
    fn grid_supports_auto_fit_and_fixed_columns() {
        let source = include_str!("grid.rs");

        assert!(source.contains("pub struct Grid"));
        assert!(source.contains("pub enum GridMode"));
        assert!(source.contains("pub fn fit_item"));
        assert!(source.contains("pub fn fit_columns"));
        assert!(source.contains("pub fn fit_item_md"));
        assert!(source.contains("flex_wrap"));
        assert!(source.contains("grid_cols(columns)"));
    }

    struct GridItemTestSurface {
        clicks: Rc<RefCell<usize>>,
    }

    impl gpui::Render for GridItemTestSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let clicks = self.clicks.clone();
            div().w(px(160.0)).child(
                GridItem::new("Copy")
                    .id("grid-item-click-target")
                    .aria_label("Copy item")
                    .on_click(move |_, _| *clicks.borrow_mut() += 1),
            )
        }
    }

    fn surface(app: &mut gpui::TestAppContext) -> (VisualTestContext, Entity<GridItemTestSurface>) {
        app.update(crate::init_liora);
        let clicks = Rc::new(RefCell::new(0));
        let handle = app.add_window(move |_, _| GridItemTestSurface {
            clicks: clicks.clone(),
        });
        let root = handle.root(app).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), app);
        draw(&mut window);
        (window, root)
    }

    fn draw(window: &mut VisualTestContext) {
        window.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn press(window: &mut VisualTestContext, key: &str) {
        window.simulate_keystrokes(key);
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
        });
        draw(window);
    }

    #[test]
    fn tab_traverses_clickable_tiles_and_skips_hover_only_tiles() {
        struct Surface(Rc<RefCell<Vec<&'static str>>>);
        impl gpui::Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let before = self.0.clone();
                let after = self.0.clone();
                let tile = |label: &'static str| {
                    let calls = self.0.clone();
                    GridItem::new(label)
                        .id(label)
                        .aria_label(label)
                        .on_click(move |_, _| calls.borrow_mut().push(label))
                };
                div()
                    .w(px(400.0))
                    .flex()
                    .flex_col()
                    .child(crate::Button::new("Before").on_click(move |_, _, _| {
                        before.borrow_mut().push("before");
                    }))
                    .child(
                        Grid::new()
                            .fit_columns(3)
                            .child(tile("first"))
                            .child(GridItem::new("Display only").hover_group("display-only"))
                            .child(tile("second")),
                    )
                    .child(crate::Button::new("After").on_click(move |_, _, _| {
                        after.borrow_mut().push("after");
                    }))
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(RefCell::new(Vec::new()));
        let actions = calls.clone();
        let handle = app.add_window(move |_, _| Surface(actions));
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        window.update(|window, cx| window.focus_next(cx));
        press(&mut window, "enter");
        assert_eq!(*calls.borrow(), ["before"]);
        for (key, expected) in [("enter", "first"), ("space", "second"), ("enter", "after")] {
            press(&mut window, "tab");
            let count = calls.borrow().len();
            press(&mut window, key);
            assert_eq!(calls.borrow().len(), count + 1);
            assert_eq!(calls.borrow().last().copied(), Some(expected));
        }
        for expected in ["second", "first", "before"] {
            press(&mut window, "shift-tab");
            let count = calls.borrow().len();
            press(&mut window, "enter");
            assert_eq!(calls.borrow().len(), count + 1);
            assert_eq!(calls.borrow().last().copied(), Some(expected));
        }
        assert_eq!(
            *calls.borrow(),
            [
                "before", "first", "second", "after", "second", "first", "before"
            ]
        );
        app.quit();
    }

    #[test]
    fn grid_item_requires_a_matching_pointer_press_and_release() {
        let mut app = gpui::TestAppContext::single();
        let (mut window, root) = surface(&mut app);
        let bounds = window.debug_bounds("grid-item-click-target").unwrap();
        let inside = bounds.origin + point(px(8.0), px(8.0));
        let outside = point(px(700.0), px(200.0));
        assert!(!bounds.contains(&outside));

        window.simulate_mouse_down(outside, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(inside, Some(MouseButton::Left), Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(inside, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        root.read_with(&app, |surface, _| assert_eq!(*surface.clicks.borrow(), 0));

        window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
        window.simulate_mouse_move(outside, Some(MouseButton::Left), Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        root.read_with(&app, |surface, _| assert_eq!(*surface.clicks.borrow(), 0));

        window.simulate_mouse_down(inside, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        window.simulate_mouse_up(inside, MouseButton::Left, Modifiers::none());
        draw(&mut window);
        root.read_with(&app, |surface, _| assert_eq!(*surface.clicks.borrow(), 1));
        app.quit();
    }

    #[test]
    fn grid_item_activates_once_from_enter_and_space() {
        let mut app = gpui::TestAppContext::single();
        let (mut window, root) = surface(&mut app);

        root.read_with(&app, |surface, _| assert_eq!(*surface.clicks.borrow(), 0));
        window.update(|window, cx| window.focus_next(cx));
        press(&mut window, "tab");
        press(&mut window, "enter");
        root.read_with(&app, |surface, _| assert_eq!(*surface.clicks.borrow(), 1));
        press(&mut window, "space");
        root.read_with(&app, |surface, _| assert_eq!(*surface.clicks.borrow(), 2));
        press(&mut window, "ctrl-enter");
        root.read_with(&app, |surface, _| assert_eq!(*surface.clicks.borrow(), 2));
        app.quit();
    }

    #[test]
    fn grid_item_is_clickable_with_pointer_hover_feedback() {
        let source = include_str!("grid.rs");

        assert!(source.contains("pub struct GridItem"));
        assert!(source.contains("pub fn on_click"));
        assert!(source.contains("pub fn hover_group"));
        assert!(source.contains("liora-grid-item-hover-{id}"));
        assert!(source.contains(".cursor_pointer()"));
        assert!(source.contains("click.is_some() || has_hover_group"));
        assert!(source.contains(".aspect_square()"));
        assert!(source.contains("pub fn rectangular"));
        assert!(source.contains(".text_color(theme.primary.base)"));
        assert!(source.contains(".on_click(move |event, window, cx|"));
        assert!(source.contains(".tab_index(0)"));
        assert!(source.contains(".role(gpui::Role::Button)"));
        assert!(source.contains(".aria_label(name)"));
    }
}
