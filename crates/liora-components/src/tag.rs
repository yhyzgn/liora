//! Tag module.
//!
//! This public module implements the Liora tag/chip component for labels, status, and closable tokens. It keeps the reusable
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

use crate::gpui_compat::element_id;
use gpui::{
    AnyElement, App, ElementId, IntoElement, Pixels, RenderOnce, SharedString,
    ViewElement as Component, Window, div, prelude::*, px,
};
use liora_core::{Config, LocalizedText};
use liora_icons::Icon;
use liora_icons_lucide::IconName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control tag type behavior.
pub enum TagType {
    #[default]
    /// Uses informational semantic color tokens.
    Info,
    /// Uses success semantic color tokens.
    Success,
    /// Uses warning semantic color tokens.
    Warning,
    /// Uses danger semantic color tokens.
    Danger,
}

impl TagType {
    // Tags and operation statuses share a tinted background and a higher-contrast ink.
    pub(crate) fn subtle_colors(self, theme: &liora_theme::Theme) -> (gpui::Hsla, gpui::Hsla) {
        let color = match self {
            TagType::Info => theme.primary.base,
            TagType::Success => theme.success.base,
            TagType::Warning => theme.warning.base,
            TagType::Danger => theme.danger.base,
        };

        // Keep the fill and outline tied to the semantic token. Only adjust built-in
        // inks that fail over a tinted selection, never a host's replacement color.
        let ink = match (theme.name.as_str(), self) {
            ("light", TagType::Info | TagType::Success) if color == gpui::rgb(0x107a4a).into() => {
                gpui::rgb(0x0d663e).into()
            }
            ("light", TagType::Danger) if color == gpui::rgb(0xd03050).into() => {
                gpui::rgb(0xab1f3f).into()
            }
            ("light", TagType::Warning) if color == gpui::rgb(0xf0a020).into() => {
                gpui::rgb(0x935700).into()
            }
            ("dark", TagType::Danger) if color == gpui::rgb(0xe88080).into() => {
                gpui::rgb(0xff9797).into()
            }
            _ => color,
        };
        (color, ink)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control tag size behavior.
pub enum TagSize {
    /// Uses compact sizing metrics.
    Small,
    #[default]
    /// Uses the default neutral treatment.
    Default,
    /// Uses expanded sizing metrics.
    Large,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control tag effect behavior.
pub enum TagEffect {
    /// Uses the `Dark` option for `TagEffect`.
    Dark,
    #[default]
    /// Uses the `Light` option for `TagEffect`.
    Light,
    /// Uses the `Plain` option for `TagEffect`.
    Plain,
}

/// Fluent native GPUI component for rendering Liora tag.
pub struct Tag {
    id: ElementId,
    #[cfg(test)]
    close_selector: Option<&'static str>,
    label: LocalizedText,
    tag_type: TagType,
    size: TagSize,
    effect: TagEffect,
    closable: bool,
    round: bool,
    on_close: Option<Box<dyn Fn(&mut Window, &mut App) + 'static>>,
}

impl Tag {
    /// Creates `Tag` initialized from the supplied label.
    #[track_caller]
    pub fn new(label: impl Into<LocalizedText>) -> Self {
        Self {
            id: std::panic::Location::caller().into(),
            #[cfg(test)]
            close_selector: None,
            label: label.into(),
            tag_type: TagType::Info,
            size: TagSize::Default,
            effect: TagEffect::Light,
            closable: false,
            round: false,
            on_close: None,
        }
    }

    /// Sets the stable element ID used by GPUI state and hit testing.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the tag type value used by the component.
    pub fn tag_type(mut self, t: TagType) -> Self {
        self.tag_type = t;
        self
    }

    /// Applies the success semantic visual variant.
    pub fn success(mut self) -> Self {
        self.tag_type = TagType::Success;
        self
    }

    /// Applies the warning semantic visual variant.
    pub fn warning(mut self) -> Self {
        self.tag_type = TagType::Warning;
        self
    }

    /// Applies the danger semantic visual variant.
    pub fn danger(mut self) -> Self {
        self.tag_type = TagType::Danger;
        self
    }

    /// Applies the informational semantic visual variant.
    pub fn info(mut self) -> Self {
        self.tag_type = TagType::Info;
        self
    }

    /// Sets the visual size preset for the tag.
    ///
    /// Adjusts height, horizontal padding, font size, and close button hit area together.
    pub fn size(mut self, s: TagSize) -> Self {
        self.size = s;
        self
    }

    /// Uses the compact size preset.
    pub fn small(mut self) -> Self {
        self.size = TagSize::Small;
        self
    }

    /// Uses the large size preset.
    pub fn large(mut self) -> Self {
        self.size = TagSize::Large;
        self
    }

    /// Sets the effect value used by the component.
    pub fn effect(mut self, e: TagEffect) -> Self {
        self.effect = e;
        self
    }

    /// Switches the tag to the solid filled dark effect.
    ///
    /// Uses the semantic base color as the fill with an accessible contrasting foreground.
    pub fn dark(mut self) -> Self {
        self.effect = TagEffect::Dark;
        self
    }

    /// Sets the plain value used by the component.
    pub fn plain(mut self) -> Self {
        self.effect = TagEffect::Plain;
        self
    }

    /// Shows the close affordance.
    pub fn closable(mut self, c: bool) -> Self {
        self.closable = c;
        self
    }

    /// Toggles round behavior.
    pub fn round(mut self, r: bool) -> Self {
        self.round = r;
        self
    }

    /// Registers a callback that runs when close occurs.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Tag {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Borrow theme tokens instead of cloning the full Theme struct on every tag render.
        let theme = &cx.global::<Config>().theme;
        let on_close = self.on_close;
        let tag_id = self.id.clone();
        let close_selector = format!("{tag_id:?}-close");
        #[cfg(test)]
        let close_selector = self
            .close_selector
            .map(str::to_owned)
            .unwrap_or(close_selector);

        let (color, ink) = self.tag_type.subtle_colors(theme);
        let (bg, border, text_color) = match self.effect {
            TagEffect::Light => (color.opacity(0.1), color.opacity(0.2), ink),
            TagEffect::Dark => (
                color,
                color,
                crate::filled_foreground_or(color, theme.neutral.inverted),
            ),
            TagEffect::Plain => (theme.neutral.body, color.opacity(0.4), ink),
        };
        let primary_base = theme.primary.base;
        let radius_sm = theme.radius.sm;

        let (padding_x, height, text_size) = match self.size {
            TagSize::Small => (px(8.0), px(20.0), px(11.0)),
            TagSize::Default => (px(10.0), px(24.0), px(12.0)),
            TagSize::Large => (px(12.0), px(32.0), px(14.0)),
        };

        // Expand the 10 px glyph and its two 2 px focus borders into the end padding.
        // Keep the outer width stable so adjacent tags wrap at the same point.
        let close_size = (height - px(2.)).min(px(24.));
        let end_padding = if self.closable {
            padding_x - (close_size - px(14.))
        } else {
            padding_x
        };
        let radius = if self.round {
            height / 2.0
        } else {
            px(radius_sm)
        };
        let label = self.label.resolve(cx);

        div()
            .id(tag_id)
            .flex()
            .items_center()
            .justify_center()
            .h(height)
            .pl(padding_x)
            .pr(end_padding)
            .bg(bg)
            .border_1()
            .border_color(border)
            .rounded(radius)
            .text_size(text_size)
            .text_color(text_color)
            .child(
                div()
                    .id(element_id("label"))
                    .role(gpui::Role::Label)
                    .aria_value(label.clone())
                    .child(label),
            )
            .when(self.closable, |s| {
                s.child(
                    div()
                        .id(element_id("close-btn"))
                        .debug_selector(move || close_selector.clone())
                        .ml_1()
                        .size(close_size)
                        .rounded(if self.round { close_size / 2. } else { px(2.) })
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .tab_index(0)
                        .role(gpui::Role::Button)
                        .border_2()
                        .border_color(primary_base.opacity(0.0))
                        .focus_visible(move |style| style.border_color(primary_base))
                        .aria_label(liora_core::locales::tr(
                            cx,
                            liora_core::locales::common::close,
                        ))
                        .child(Icon::new(IconName::X).size(px(10.0)).color(text_color))
                        .hover(|s| s.bg(text_color.opacity(0.2)))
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
                            // Ignore non-left or mismatched mouse button releases so right-clicking
                            // a tag close button never accidentally deletes the tag.
                            if let gpui::ClickEvent::Mouse(mouse) = event
                                && (mouse.down.button != gpui::MouseButton::Left
                                    || mouse.up.button != gpui::MouseButton::Left)
                            {
                                return;
                            }
                            if let Some(ref f) = on_close {
                                f(window, cx);
                            }
                        }),
                )
            })
    }
}

impl IntoElement for Tag {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control tag flow align behavior.
pub enum TagFlowAlign {
    #[default]
    /// Aligns content using the start position.
    Start,
    /// Aligns content using the center position.
    Center,
    /// Aligns content using the end position.
    End,
}

/// Fluent native GPUI component for rendering Liora tag flow.
pub struct TagFlow {
    tags: Vec<AnyElement>,
    gap: Pixels,
    align: TagFlowAlign,
    max_rows: Option<usize>,
    estimated_items_per_row: usize,
    collapsed: bool,
    overflow_indicator: Option<SharedString>,
}

impl TagFlow {
    /// Creates `TagFlow` with default theme-driven styling and no optional callbacks attached.
    pub fn new(tags: impl IntoIterator<Item = Tag>) -> Self {
        Self {
            tags: tags.into_iter().map(|tag| tag.into_any_element()).collect(),
            gap: px(8.0),
            align: TagFlowAlign::Start,
            max_rows: None,
            estimated_items_per_row: 4,
            collapsed: false,
            overflow_indicator: None,
        }
    }

    /// Creates this value from elements.
    pub fn from_elements(tags: impl IntoIterator<Item = impl IntoElement>) -> Self {
        Self {
            tags: tags.into_iter().map(|tag| tag.into_any_element()).collect(),
            gap: px(8.0),
            align: TagFlowAlign::Start,
            max_rows: None,
            estimated_items_per_row: 4,
            collapsed: false,
            overflow_indicator: None,
        }
    }

    /// Sets the spacing between child elements.
    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = gap.into().max(px(0.0));
        self
    }

    /// Sets cross-axis alignment for child content.
    pub fn align(mut self, align: TagFlowAlign) -> Self {
        self.align = align;
        self
    }

    /// Centers content on both layout axes.
    pub fn center(self) -> Self {
        self.align(TagFlowAlign::Center)
    }

    /// Sets the end value used by the component.
    pub fn end(self) -> Self {
        self.align(TagFlowAlign::End)
    }

    /// Sets the maximum rows limit.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = Some(rows.max(1));
        self.collapsed = true;
        self
    }

    /// Sets the estimated items per row value used by the component.
    pub fn estimated_items_per_row(mut self, count: usize) -> Self {
        self.estimated_items_per_row = count.max(1);
        self
    }

    /// Sets the collapsed value used by the component.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Sets the expanded value used by the component.
    pub fn expanded(self) -> Self {
        self.collapsed(false)
    }

    /// Sets the overflow indicator value used by the component.
    pub fn overflow_indicator(mut self, label: impl Into<SharedString>) -> Self {
        self.overflow_indicator = Some(label.into());
        self
    }

    fn visible_count(&self) -> usize {
        if !self.collapsed {
            return self.tags.len();
        }
        self.max_rows
            .map(|rows| rows.saturating_mul(self.estimated_items_per_row))
            .unwrap_or(self.tags.len())
            .min(self.tags.len())
    }
}

impl RenderOnce for TagFlow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let visible_count = self.visible_count();
        let hidden_count = self.tags.len().saturating_sub(visible_count);
        let overflow_label = self
            .overflow_indicator
            .clone()
            .unwrap_or_else(|| format!("+{hidden_count}").into());
        let tags = self
            .tags
            .into_iter()
            .take(visible_count)
            .chain((hidden_count > 0).then(|| {
                Tag::new(overflow_label)
                    .plain()
                    .round(true)
                    .into_any_element()
            }));

        div()
            .flex()
            .flex_wrap()
            .gap(self.gap)
            .when(self.align == TagFlowAlign::Center, |s| s.justify_center())
            .when(self.align == TagFlowAlign::End, |s| s.justify_end())
            .children(tags)
    }
}

impl IntoElement for TagFlow {
    type Element = Component<Self>;

    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    #[test]
    fn subtle_tag_text_is_readable_on_normal_and_selected_rows() {
        // Model both translucent layers so a white-page check cannot mask a selected-row failure.
        let luminance = |color: gpui::Hsla| {
            let rgb: gpui::Rgba = color.into();
            let linear = |v: f32| {
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(rgb.r) + 0.7152 * linear(rgb.g) + 0.0722 * linear(rgb.b)
        };
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        app.add_empty_window().update(|window, cx| {
            for theme in [liora_theme::Theme::light(), liora_theme::Theme::dark()] {
                cx.global_mut::<Config>().theme = theme.clone();
                let card = theme.neutral.card;
                for kind in [
                    TagType::Info,
                    TagType::Success,
                    TagType::Danger,
                    TagType::Warning,
                ] {
                    for effect in [TagEffect::Light, TagEffect::Plain] {
                        let mut el = Tag::new("待处理")
                            .tag_type(kind)
                            .effect(effect)
                            .render(window, cx)
                            .into_any_element();
                        let tag = el.downcast_mut::<gpui::Stateful<gpui::Div>>().unwrap();
                        let text = luminance(tag.text_style().color.unwrap());
                        let tint = match kind {
                            TagType::Info => theme.primary.base,
                            TagType::Success => theme.success.base,
                            TagType::Danger => theme.danger.base,
                            TagType::Warning => theme.warning.base,
                        };
                        for row in [card, card.blend(theme.primary.light_9)] {
                            let bg = luminance(if effect == TagEffect::Plain {
                                theme.neutral.body
                            } else {
                                row.blend(tint.opacity(0.1))
                            });
                            let contrast = (text.max(bg) + 0.05) / (text.min(bg) + 0.05);
                            assert!(
                                contrast >= 4.5,
                                "{} {kind:?} {effect:?} {contrast}",
                                theme.name
                            );
                        }
                    }
                }
            }
        });
        app.quit();
    }

    #[test]
    fn dark_tag_uses_opaque_fill_contrast_and_preserves_translucent_foreground() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        app.add_empty_window().update(|window, cx| {
            for alpha in [1.0, 0.5, 0.0] {
                let mut theme = liora_theme::Theme::dark();
                theme.primary.base = gpui::white().opacity(alpha);
                let legacy = theme.neutral.inverted;
                cx.global_mut::<Config>().theme = theme;
                for effect in [TagEffect::Dark, TagEffect::Light, TagEffect::Plain] {
                    let mut tag = Tag::new("Filled tag")
                        .effect(effect)
                        .render(window, cx)
                        .into_any_element();
                    let tag = tag
                        .downcast_mut::<gpui::Stateful<gpui::Div>>()
                        .expect("Tag root div");
                    let expected = match effect {
                        TagEffect::Dark if alpha == 1.0 => gpui::black(),
                        TagEffect::Dark => legacy,
                        _ => gpui::white().opacity(alpha),
                    };
                    assert_eq!(tag.text_style().color, Some(expected), "{effect:?} {alpha}");
                }
            }
        });
        app.quit();
    }

    #[test]
    fn tag_flow_tracks_gap_and_alignment() {
        let flow = TagFlow::new([Tag::new("A"), Tag::new("B")])
            .gap(px(12.0))
            .center();

        assert_eq!(flow.gap, px(12.0));
        assert_eq!(flow.align, TagFlowAlign::Center);
        assert_eq!(flow.tags.len(), 2);
    }

    #[test]
    fn tag_flow_tracks_collapse_options() {
        let flow = TagFlow::new([
            Tag::new("A"),
            Tag::new("B"),
            Tag::new("C"),
            Tag::new("D"),
            Tag::new("E"),
        ])
        .max_rows(2)
        .estimated_items_per_row(2)
        .overflow_indicator("more");

        assert_eq!(flow.visible_count(), 4);
        assert_eq!(flow.max_rows, Some(2));
        assert_eq!(flow.estimated_items_per_row, 2);
        assert!(flow.collapsed);
    }

    #[test]
    fn wrapped_closers_fit_each_size_and_cancel_when_released_over_a_neighbor()
    -> Result<(), &'static str> {
        use gpui::{Modifiers, MouseButton, point};

        struct Wrapped(Rc<Cell<usize>>);
        impl gpui::Render for Wrapped {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let sizes = [TagSize::Small, TagSize::Default, TagSize::Large];
                let tags = sizes.into_iter().enumerate().map(|(index, size)| {
                    let clicked = self.0.clone();
                    let mut tag = Tag::new("Tag")
                        .id(("item", index))
                        .size(size)
                        .closable(true)
                        .on_close(move |_, _| clicked.set(index));
                    tag.close_selector = Some(["small", "default", "large"][index]);
                    tag
                });
                div().w(px(90.)).child(TagFlow::new(tags))
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let clicked = Rc::new(Cell::new(usize::MAX));
        let handle = app.add_window(|_, _| Wrapped(clicked.clone()));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        let [Some(small), Some(default), Some(large)] =
            ["small", "default", "large"].map(|name| window.debug_bounds(name))
        else {
            return Err("missing close target");
        };
        assert!(small.bottom() < default.top() && default.bottom() < large.top());
        // Releasing on a different row must not commit either action.
        window.simulate_mouse_down(small.center(), MouseButton::Left, Modifiers::none());
        window.simulate_mouse_up(default.center(), MouseButton::Left, Modifiers::none());
        assert_eq!(clicked.get(), usize::MAX);
        for (index, (bounds, side)) in [(small, 18.), (default, 22.), (large, 24.)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(bounds.size, size(px(side), px(side)));
            window.simulate_click(
                point(bounds.right() - px(1.), bounds.center().y),
                Modifiers::none(),
            );
            assert_eq!(clicked.get(), index);
        }
        app.quit();
        Ok(())
    }

    struct DefaultTagSurface {
        ids: Rc<RefCell<Vec<ElementId>>>,
        calls: [Rc<Cell<usize>>; 2],
    }

    impl gpui::Render for DefaultTagSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            self.ids.borrow_mut().clear();
            let first_calls = self.calls[0].clone();
            let second_calls = self.calls[1].clone();
            let mut first = Tag::new("same label")
                .closable(true)
                .on_close(move |_, _| first_calls.set(first_calls.get() + 1));
            let mut second = Tag::new("same label")
                .closable(true)
                .on_close(move |_, _| second_calls.set(second_calls.get() + 1));
            self.ids
                .borrow_mut()
                .extend([first.id.clone(), second.id.clone()]);
            // Pinned GPUI debug_bounds accepts only static selectors; identity stays untouched.
            first.close_selector = Some("default-first-close");
            second.close_selector = Some("default-second-close");
            div().flex().items_start().gap_2().children([first, second])
        }
    }

    struct TagSurface {
        first_closable: bool,
        second_closable: bool,
        first_calls: Rc<Cell<usize>>,
        second_calls: Rc<Cell<usize>>,
    }

    impl gpui::Render for TagSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let first_calls = self.first_calls.clone();
            let second_calls = self.second_calls.clone();
            div().children([
                Tag::new("same label")
                    .id("tag-first")
                    .closable(self.first_closable)
                    .on_close(move |_, _| first_calls.set(first_calls.get() + 1)),
                Tag::new("same label")
                    .id("tag-second")
                    .closable(self.second_closable)
                    .on_close(move |_, _| second_calls.set(second_calls.get() + 1)),
            ])
        }
    }

    fn draw(window: &mut gpui::VisualTestContext) {
        window.update(|window, cx| window.draw(cx));
    }

    fn release_key(window: &mut gpui::VisualTestContext, key: &str) {
        window.update(|window, cx| {
            let keystroke = gpui::Keystroke::parse_with_os(key, cx.platform_info().os)
                .expect("valid test keystroke");
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
        });
    }

    #[test]
    fn same_label_siblings_click_only_their_own_tag() -> Result<(), &'static str> {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = [Rc::new(Cell::new(0)), Rc::new(Cell::new(0))];
        let ids = Rc::new(RefCell::new(Vec::new()));
        let handle = app.open_window(size(px(400.0), px(120.0)), {
            let calls = calls.clone();
            let ids = ids.clone();
            move |_, _| DefaultTagSurface { ids, calls }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        for (index, selector) in ["default-first-close", "default-second-close"]
            .into_iter()
            .enumerate()
        {
            draw(&mut window);
            assert_eq!(ids.borrow().len(), 2);
            assert_ne!(ids.borrow()[0], ids.borrow()[1]);
            let bounds = window
                .debug_bounds(selector)
                .ok_or("Tag close child bounds are missing after draw")?;
            assert!(bounds.left() >= px(0.0) && bounds.top() >= px(0.0));
            assert!(bounds.right() <= px(400.0) && bounds.bottom() <= px(120.0));
            assert!(bounds.size.width > px(0.0) && bounds.size.height > px(0.0));
            window.simulate_click(bounds.center(), gpui::Modifiers::none());
            assert_eq!(calls[0].get(), 1);
            assert_eq!(calls[1].get(), index);
        }
        app.quit();
        Ok(())
    }

    #[test]
    fn closers_are_tab_stops_and_enter_space_activate_the_focused_sibling() {
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let first_calls = Rc::new(Cell::new(0));
        let second_calls = Rc::new(Cell::new(0));
        let handle = app.open_window(size(px(240.0), px(80.0)), {
            let first_calls = first_calls.clone();
            let second_calls = second_calls.clone();
            move |_, _| TagSurface {
                first_closable: true,
                second_closable: true,
                first_calls,
                second_calls,
            }
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        window.update(|window, cx| window.focus_next(cx));
        window.simulate_keystrokes("enter");
        release_key(&mut window, "enter");
        assert_eq!(first_calls.get(), 1, "Enter activates the first closer");
        assert_eq!(second_calls.get(), 0);

        window.simulate_keystrokes("tab");
        window.simulate_keystrokes("space");
        release_key(&mut window, "space");
        assert_eq!(first_calls.get(), 1);
        assert_eq!(second_calls.get(), 1, "Space activates the second closer");
        window.simulate_keystrokes("shift-tab");
        window.simulate_keystrokes("enter");
        release_key(&mut window, "enter");
        assert_eq!(
            first_calls.get(),
            2,
            "Shift-Tab returns to the first closer"
        );
        assert_eq!(second_calls.get(), 1);
        app.quit();
    }

    #[test]
    fn nonclosable_tag_does_not_interrupt_tab_between_buttons() -> Result<(), &'static str> {
        struct Surface(Rc<Cell<usize>>);
        impl gpui::Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let calls = self.0.clone();
                div()
                    .flex()
                    .items_start()
                    .child(crate::Button::new("Before").id("before"))
                    .child(Tag::new("nonclosable"))
                    .child(
                        crate::Button::new("After")
                            .id("after")
                            .on_click(move |_, _, _| calls.set(calls.get() + 1)),
                    )
            }
        }
        let mut app = gpui::TestAppContext::single();
        app.update(crate::init_liora);
        let calls = Rc::new(Cell::new(0));
        let handle = app.open_window(size(px(400.0), px(120.0)), {
            let calls = calls.clone();
            move |_, _| Surface(calls)
        });
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        draw(&mut window);
        window.update(|window, cx| window.focus_next(cx));
        let before = window
            .update(|window, cx| window.focused(cx))
            .ok_or("Before button focus is missing before Tab past the nonclosable tag")?;
        window.simulate_keystrokes("tab");
        let after = window
            .update(|window, cx| window.focused(cx))
            .ok_or("After button focus is missing after Tab past the nonclosable tag")?;
        assert_ne!(before, after);
        window.simulate_keystrokes("enter");
        release_key(&mut window, "enter");
        assert_eq!(calls.get(), 1, "Tab skips the nonclosable tag to After");
        window.simulate_keystrokes("shift-tab");
        assert!(window.update(|window, _| before.is_focused(window)));
        app.quit();
        Ok(())
    }
}
