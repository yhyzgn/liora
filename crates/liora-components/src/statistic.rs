//! Statistic module
//!
//! This public module implements the Liora statistic/metric display component with optional icon. It keeps the reusable
//! component logic inside `liora-components` rather than host applications so
//! downstream GPUI applications can compose the same behavior with their own
//! app state, assets, and release policy
//!
//! ## Usage model
//!
//! Components in this module render native GPUI element trees. Stateless builder
//! values can be constructed inline, while controls with focus, selection,
//! popup, drag, or editing state should be stored as `gpui::Entity<T>` fields in
//! the parent view so state survives GPUI render passes
//!
//! ## Design contract
//!
//! The implementation should use Liora theme tokens from `liora-core` and
//! `liora-theme`, keep accessibility-oriented keyboard/pointer behavior close to
//! the component, and avoid app-specific host-application resources in this SDK
//! crate

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};
use liora_core::Config;
use liora_icons::{Icon, IntoIconPath};

fn statistic_text_elements(
    id: ElementId,
    title: SharedString,
    value: SharedString,
    color: Hsla,
    theme: &liora_theme::Theme,
) -> (impl gpui::Element + use<>, impl gpui::Element + use<>) {
    // Share the typed identity so a changing metric never reformats its call site or child IDs.
    let id = std::sync::Arc::new(id);
    let title = div()
        .id(ElementId::NamedChild(id.clone(), "title".into()))
        .role(gpui::Role::Label)
        .aria_value(title.clone())
        .text_sm()
        .text_color(theme.neutral.text_3)
        .child(title);
    let value = div()
        .id(ElementId::NamedChild(id, "value".into()))
        .role(gpui::Role::Label)
        .aria_value(value.clone())
        .text_2xl()
        .line_height(px(32.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(color)
        .child(value);
    (title, value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control statistic layout behavior
pub enum StatisticLayout {
    /// Lays out content in the vertical direction
    Vertical,
    /// Uses compact horizontal metric layout
    HorizontalCompact,
    /// Uses horizontal layout with value and title separated
    HorizontalBetween,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control statistic icon position behavior
pub enum StatisticIconPosition {
    /// Places the overlay to the left of the anchor
    Left,
    /// Places the overlay to the right of the anchor
    Right,
}

/// Fluent native GPUI component for rendering Liora statistic
pub struct Statistic {
    id: ElementId,
    title: SharedString,
    value: SharedString,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    value_color: Option<Hsla>,
    icon: Option<String>,
    icon_position: StatisticIconPosition,
    icon_color: Option<Hsla>,
    layout: StatisticLayout,
}

impl Statistic {
    /// Creates `Statistic` initialized from the supplied title, and value
    ///
    /// Identity is stable at the constructor callsite across title and value updates
    /// Use distinct `id` values for siblings constructed in a loop or shared helper
    #[track_caller]
    pub fn new(title: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            id: std::panic::Location::caller().into(),
            title: title.into(),
            value: value.into(),
            prefix: None,
            suffix: None,
            value_color: None,
            icon: None,
            icon_position: StatisticIconPosition::Right,
            icon_color: None,
            layout: StatisticLayout::Vertical,
        }
    }

    /// Sets a stable identity for instances constructed from the same callsite
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = ElementId::Name(id.into());
        self
    }

    /// Sets the prefix value used by the component
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// Sets the suffix value used by the component
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    /// Sets the value color used by the rendered component
    pub fn value_color(mut self, color: Hsla) -> Self {
        self.value_color = Some(color);
        self
    }

    /// Sets the icon displayed beside the value
    pub fn icon(mut self, icon: impl IntoIconPath) -> Self {
        self.icon = Some(icon.icon_path().into_owned());
        self
    }

    /// Sets the icon position rendered by the component
    pub fn icon_position(mut self, position: StatisticIconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// Sets the icon left rendered by the component
    pub fn icon_left(self) -> Self {
        self.icon_position(StatisticIconPosition::Left)
    }

    /// Sets the icon right rendered by the component
    pub fn icon_right(self) -> Self {
        self.icon_position(StatisticIconPosition::Right)
    }

    /// Sets the icon color used by the rendered component
    pub fn icon_color(mut self, color: Hsla) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// Selects the layout used by the component
    pub fn layout(mut self, layout: StatisticLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Uses vertical orientation or gradient direction
    pub fn vertical(self) -> Self {
        self.layout(StatisticLayout::Vertical)
    }

    /// Uses horizontal orientation or gradient direction
    pub fn horizontal(self) -> Self {
        self.horizontal_compact()
    }

    /// Sets the horizontal compact value used by the component
    pub fn horizontal_compact(self) -> Self {
        self.layout(StatisticLayout::HorizontalCompact)
    }

    /// Sets the horizontal between value used by the component
    pub fn horizontal_between(self) -> Self {
        self.layout(StatisticLayout::HorizontalBetween)
    }

    fn resolved_icon_color(&self, value_color: Hsla) -> Hsla {
        self.icon_color.unwrap_or(value_color)
    }
}

impl RenderOnce for Statistic {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = &cx.global::<Config>().theme;
        let value_line_height = px(32.0);
        let value_color = self.value_color.unwrap_or(theme.neutral.text_1);
        let icon_color = self.resolved_icon_color(value_color);
        let icon_position = self.icon_position;

        let (title, value) =
            statistic_text_elements(self.id, self.title, self.value, value_color, theme);

        let icon = self.icon.map(|path| {
            Icon::new(path)
                .size(px(18.0))
                .color(icon_color)
                .into_any_element()
        });
        let (leading_icon, trailing_icon) = match icon_position {
            StatisticIconPosition::Left => (icon, None),
            StatisticIconPosition::Right => (None, icon),
        };

        let value_line = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .when_some(self.prefix, |s, p| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(value_line_height)
                        .child(p),
                )
            })
            .when_some(leading_icon, |s, icon| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(value_line_height)
                        .child(icon),
                )
            })
            .child(value)
            .when_some(trailing_icon, |s, icon| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(value_line_height)
                        .child(icon),
                )
            })
            .when_some(self.suffix, |s, p| {
                s.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(value_line_height)
                        .child(p),
                )
            });

        match self.layout {
            StatisticLayout::Vertical => div()
                .flex()
                .flex_col()
                .gap_1()
                .child(title)
                .child(value_line),
            StatisticLayout::HorizontalCompact => div()
                .flex()
                .flex_row()
                .items_center()
                .gap_4()
                .child(title)
                .child(value_line),
            StatisticLayout::HorizontalBetween => div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .w_full()
                .child(title)
                .child(value_line),
        }
    }
}

impl IntoElement for Statistic {
    type Element = gpui::ViewElement<Self>;
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liora_icons_lucide::IconName;

    #[test]
    fn statistic_horizontal_helpers_set_layout() {
        assert_eq!(
            Statistic::new("Visitors", "1,024")
                .horizontal_compact()
                .layout,
            StatisticLayout::HorizontalCompact
        );
        assert_eq!(
            Statistic::new("Visitors", "1,024")
                .horizontal_between()
                .layout,
            StatisticLayout::HorizontalBetween
        );
    }

    #[test]
    fn statistic_icon_helpers_set_position_and_color() {
        let icon_color = gpui::red();
        let statistic = Statistic::new("Growth", "12.5")
            .icon(IconName::TrendingUp)
            .icon_left()
            .icon_color(icon_color);

        assert_eq!(statistic.icon_position, StatisticIconPosition::Left);
        assert!(statistic.icon.is_some());
        assert_eq!(statistic.icon_color, Some(icon_color));
    }

    #[test]
    fn statistic_icon_color_defaults_to_value_color() {
        let value_color = gpui::green();
        assert_eq!(
            Statistic::new("Growth", "12.5")
                .icon(IconName::TrendingUp)
                .resolved_icon_color(value_color),
            value_color
        );
    }

    struct StatisticSurface {
        layout: StatisticLayout,
        position: StatisticIconPosition,
    }

    impl gpui::Render for StatisticSurface {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().w(px(400.0)).underline().child(
                Statistic::new("Visitors", "114,514")
                    .layout(self.layout)
                    .icon_position(self.position)
                    .icon(IconName::TrendingUp)
                    .value_color(gpui::red())
                    .prefix(div().text_color(gpui::green()).child("+"))
                    .suffix(div().text_color(gpui::blue()).child("%")),
            )
        }
    }

    #[test]
    fn statistic_layout_and_affixes_keep_painted_geometry() -> gpui::Result<()> {
        let mut app = gpui::TestAppContext::single();
        let theme = liora_theme::Theme::light();
        let title_color = theme.neutral.text_3;
        app.update(|cx| liora_core::init_liora(cx, theme));
        for layout in [
            StatisticLayout::Vertical,
            StatisticLayout::HorizontalCompact,
            StatisticLayout::HorizontalBetween,
        ] {
            for position in [StatisticIconPosition::Left, StatisticIconPosition::Right] {
                let handle = app.open_window(gpui::size(px(500.0), px(160.0)), |_, _| {
                    StatisticSurface { layout, position }
                });
                let mut visual = gpui::VisualTestContext::from_window(handle.into(), &app);
                visual.update(|window, cx| -> gpui::Result<()> {
                    window.draw(cx);
                    let lines = window.painted_underlines();
                    assert_eq!(lines.len(), 4, "title, value, prefix and suffix must paint");
                    let bounds = |color| {
                        lines
                            .iter()
                            .find(|line| line.color == color)
                            .map(|line| line.bounds)
                            .ok_or_else(|| std::io::Error::other("missing painted Statistic text"))
                    };
                    let title = bounds(title_color)?;
                    let value = bounds(gpui::red())?;
                    let prefix = bounds(gpui::green())?;
                    let suffix = bounds(gpui::blue())?;
                    assert!(title.size.width.0 > 0.0);
                    assert!(value.size.width > title.size.width);
                    assert!(prefix.right() < value.left());
                    assert!(value.right() < suffix.left());
                    match layout {
                        StatisticLayout::Vertical => {
                            assert!(title.top() < value.top());
                            assert_eq!(title.left(), prefix.left());
                        }
                        StatisticLayout::HorizontalCompact | StatisticLayout::HorizontalBetween => {
                            assert!(title.right() < prefix.left());
                            assert!((title.top().0 - prefix.top().0).abs() < 8.0);
                        }
                    }
                    Ok(())
                })?;
            }
        }
        app.quit();
        Ok(())
    }

    fn exported_text(element: impl gpui::Element, expected: &str) -> gpui::Result<gpui::ElementId> {
        assert_eq!(element.a11y_role(), Some(gpui::Role::Label));
        let id = element
            .id()
            .ok_or_else(|| std::io::Error::other("missing Statistic text ID"))?;
        let mut node = gpui::accesskit::Node::new(gpui::Role::Label);
        element.write_a11y_info(&mut node);
        assert_eq!(node.role(), gpui::Role::Label);
        assert_eq!(node.value(), Some(expected));
        assert_eq!(node.label(), None);
        Ok(id)
    }

    #[test]
    fn signed_updates_share_one_native_parent_and_keep_host_formatting() -> gpui::Result<()> {
        let theme = liora_theme::Theme::light();
        let mut initial = None;
        for index in 0..1000 {
            // Use identical digits with opposite signs and localized separators.
            let text = if index % 2 == 0 {
                "+1 234,50 %"
            } else {
                "−1 234,50 %"
            };
            let statistic = Statistic::new("Change", text);
            let (title, value) = statistic_text_elements(
                statistic.id,
                statistic.title,
                statistic.value,
                gpui::red(),
                &theme,
            );
            let ElementId::NamedChild(title_parent, _) = exported_text(title, "Change")? else {
                return Err(std::io::Error::other("missing native title parent").into());
            };
            let ElementId::NamedChild(value_parent, _) = exported_text(value, text)? else {
                return Err(std::io::Error::other("missing native value parent").into());
            };
            assert!(std::sync::Arc::ptr_eq(&title_parent, &value_parent));
            assert!(matches!(*title_parent, ElementId::CodeLocation(_)));
            assert_eq!(
                initial.get_or_insert_with(|| title_parent.clone()),
                &title_parent
            );
        }
        Ok(())
    }

    #[test]
    fn statistic_title_and_value_export_accessible_metadata() -> gpui::Result<()> {
        fn repeated_statistic(id: &'static str) -> Statistic {
            Statistic::new("今日活跃用户", "114,514").id(id)
        }
        let theme = liora_theme::Theme::light();
        {
            let mut first_ids = Vec::new();
            for pass in 0..2 {
                let mut ids = Vec::new();
                for statistic in [
                    Statistic::new(
                        if pass == 0 {
                            "今日活跃用户"
                        } else {
                            "昨日活跃用户"
                        },
                        if pass == 0 { "114,514" } else { "114,515" },
                    ),
                    Statistic::new("今日活跃用户", "¥ 9,999.00"),
                    Statistic::new("", ""),
                    Statistic::new("用户 & <增长>", "−12.5%"),
                    repeated_statistic("loop-first"),
                    repeated_statistic("loop-second"),
                ] {
                    let (title, value) = (statistic.title.clone(), statistic.value.clone());
                    let (title_element, value_element) = statistic_text_elements(
                        statistic.id,
                        statistic.title,
                        statistic.value,
                        gpui::red(),
                        &theme,
                    );
                    for id in [
                        exported_text(title_element, title.as_ref())?,
                        exported_text(value_element, value.as_ref())?,
                    ] {
                        assert!(!ids.contains(&id), "sibling text IDs must be distinct");
                        ids.push(id);
                    }
                }
                if pass == 0 {
                    first_ids = ids;
                } else {
                    assert_eq!(ids, first_ids, "value updates must preserve text IDs");
                }
            }
        }
        Ok(())
    }
}
