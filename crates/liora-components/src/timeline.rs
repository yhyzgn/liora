//! Timeline module.
//!
//! This public module implements the Liora timeline component for chronological event display. It keeps the reusable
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
    AnyElement, App, Hsla, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Options that control timeline mode behavior.
pub enum TimelineMode {
    #[default]
    /// Places the timeline axis on the left and content on the right.
    Left,
    /// Places the timeline axis on the right and content on the left.
    Right,
    /// Alternates the timeline axis between the left and right for each item.
    Alternate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Options that control timeline tone behavior.
pub enum TimelineTone {
    /// Uses the primary brand-accent treatment.
    Primary,
    /// Uses success semantic color tokens.
    Success,
    /// Uses warning semantic color tokens.
    Warning,
    /// Uses danger semantic color tokens.
    Danger,
    /// Uses informational semantic color tokens.
    Info,
}

/// Data model used by timeline item rendering.
pub struct TimelineItem {
    /// Timestamp text displayed alongside a timeline item.
    pub timestamp: Option<SharedString>,
    /// Content rendered inside the component body.
    pub content: AnyElement,
    /// Color token or explicit color applied to the visual element.
    pub color: Option<Hsla>,
    /// Semantic tone used for item marker and accent colors.
    pub tone: Option<TimelineTone>,
    /// Optional icon rendered with the item.
    pub icon: Option<IconName>,
    /// Whether the timeline marker is rendered as a hollow dot.
    pub hollow: bool,
    /// Whether timestamp text is hidden for this item.
    pub hide_timestamp: bool,
    /// Preferred placement of the timestamp relative to item content.
    pub placement: TimelinePlacement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Controls where the timestamp is positioned relative to the item body.
///
/// Each item can independently place its timestamp above or below its content.
pub enum TimelinePlacement {
    #[default]
    /// Renders the timestamp above the item content.
    ///
    /// Useful when chronological dates should lead each entry visually.
    Top,
    /// Renders the timestamp below the item content.
    ///
    /// Keeps the primary event description aligned with the marker dot first.
    Bottom,
}

/// Fluent native GPUI component for rendering Liora timeline.
pub struct Timeline {
    items: Vec<TimelineItem>,
    reverse: bool,
    mode: TimelineMode,
}

impl TimelineItem {
    /// Creates `TimelineItem` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            timestamp: None,
            content: div().into_any_element(),
            color: None,
            tone: None,
            icon: None,
            hollow: false,
            hide_timestamp: false,
            placement: TimelinePlacement::Bottom,
        }
    }

    /// Sets the timestamp value used by the component.
    pub fn timestamp(mut self, t: impl Into<SharedString>) -> Self {
        self.timestamp = Some(t.into());
        self
    }

    /// Sets the rendered content element or text for this component.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }

    /// Applies an explicit color instead of the theme-derived default.
    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self.tone = None;
        self
    }

    /// Sets the tone value used by the component.
    pub fn tone(mut self, tone: TimelineTone) -> Self {
        self.tone = Some(tone);
        self.color = None;
        self
    }

    /// Applies the primary semantic visual variant.
    pub fn primary(self) -> Self {
        self.tone(TimelineTone::Primary)
    }

    /// Applies the success semantic visual variant.
    pub fn success(self) -> Self {
        self.tone(TimelineTone::Success)
    }

    /// Applies the warning semantic visual variant.
    pub fn warning(self) -> Self {
        self.tone(TimelineTone::Warning)
    }

    /// Applies the danger semantic visual variant.
    pub fn danger(self) -> Self {
        self.tone(TimelineTone::Danger)
    }

    /// Applies the informational semantic visual variant.
    pub fn info(self) -> Self {
        self.tone(TimelineTone::Info)
    }

    /// Replaces the default circular dot marker with a Lucide icon.
    ///
    /// The icon inherits the item's resolved semantic tone or explicit color.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the hollow value used by the component.
    pub fn hollow(mut self, h: bool) -> Self {
        self.hollow = h;
        self
    }

    /// Selects the popup, label, or overlay placement.
    pub fn placement(mut self, p: TimelinePlacement) -> Self {
        self.placement = p;
        self
    }

    /// Configures whether timestamp is hidden in the rendered component.
    pub fn hide_timestamp(mut self, hide: bool) -> Self {
        self.hide_timestamp = hide;
        self
    }
}

impl Timeline {
    /// Creates `Timeline` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            items: vec![],
            reverse: false,
            mode: TimelineMode::Left,
        }
    }

    /// Sets the reverse value used by the component.
    pub fn reverse(mut self, r: bool) -> Self {
        self.reverse = r;
        self
    }

    /// Selects the rendering mode used by this component.
    pub fn mode(mut self, m: TimelineMode) -> Self {
        self.mode = m;
        self
    }

    /// Adds the supplied item to the component.
    pub fn item(mut self, item: TimelineItem) -> Self {
        self.items.push(item);
        self
    }
}

impl RenderOnce for Timeline {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Borrow theme tokens without cloning the entire Theme struct per frame.
        let theme = &cx.global::<Config>().theme;
        let primary = theme.primary.base;
        let success = theme.success.base;
        let warning = theme.warning.base;
        let danger = theme.danger.base;
        let info = theme.info.base;
        let border = theme.neutral.border;
        let card = theme.neutral.card;
        let text_color = theme.neutral.text_2;
        let timestamp_color = theme.neutral.text_3;

        let mut items = self.items;
        if self.reverse {
            items.reverse();
        }
        let items_count = items.len();

        div()
            .flex()
            .flex_col()
            .w_full()
            .children(items.into_iter().enumerate().map(move |(i, item)| {
                let is_last = i + 1 == items_count;
                let dot_color = item.color.unwrap_or_else(|| match item.tone {
                    Some(TimelineTone::Primary) => primary,
                    Some(TimelineTone::Success) => success,
                    Some(TimelineTone::Warning) => warning,
                    Some(TimelineTone::Danger) => danger,
                    Some(TimelineTone::Info) => info,
                    None => border,
                });
                let axis_on_right = match self.mode {
                    TimelineMode::Left => false,
                    TimelineMode::Right => true,
                    TimelineMode::Alternate => i % 2 == 1,
                };

                // Align the 12px dot optically with the first text line (16px for top timestamp,
                // 20px for default body text) and keep the axis column fixed-width so narrow
                // containers never crush the marker.
                let dot_top_margin =
                    if item.placement == TimelinePlacement::Top && !item.hide_timestamp {
                        px(2.0)
                    } else {
                        px(4.0)
                    };

                let axis = div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .w(px(20.0))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(12.0))
                            .h(px(12.0))
                            .mt(dot_top_margin)
                            .rounded_full()
                            .bg(if item.hollow { card } else { dot_color })
                            .border_2()
                            .border_color(dot_color)
                            .when_some(item.icon, |s, icon| {
                                s.size(px(20.0))
                                    .mt(px(0.0))
                                    .bg(gpui::transparent_black())
                                    .border_0()
                                    .child(Icon::new(icon).size(px(14.0)).color(dot_color))
                            }),
                    )
                    .when(!is_last, |s| s.child(div().flex_1().w(px(2.0)).bg(border)));

                let (top_timestamp, bottom_timestamp) = if item.hide_timestamp {
                    (None, None)
                } else {
                    match item.placement {
                        TimelinePlacement::Top => (item.timestamp, None),
                        TimelinePlacement::Bottom => (None, item.timestamp),
                    }
                };

                let content = div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .flex_1()
                    .when(!is_last, |s| s.pb_6())
                    .when(axis_on_right, |s| s.items_end())
                    .when_some(top_timestamp, |s, t| {
                        s.child(div().text_xs().text_color(timestamp_color).mb_1().child(t))
                    })
                    .child(div().text_sm().text_color(text_color).child(item.content))
                    .when_some(bottom_timestamp, |s, t| {
                        s.child(div().text_xs().text_color(timestamp_color).mt_2().child(t))
                    });

                let row = div().flex().flex_row().gap_3().relative();
                match self.mode {
                    TimelineMode::Left => row.child(axis).child(content),
                    TimelineMode::Right => row.child(content).child(axis),
                    // Keep the axis centered across all alternating rows so the connector forms
                    // one continuous vertical line instead of jumping between left and right edges.
                    TimelineMode::Alternate => {
                        let spacer = div().flex_1().min_w_0();
                        if axis_on_right {
                            row.child(content).child(axis).child(spacer)
                        } else {
                            row.child(spacer).child(axis).child(content)
                        }
                    }
                }
            }))
    }
}

impl IntoElement for Timeline {
    type Element = gpui::ViewElement<Self>;
    fn into_element(self) -> Self::Element {
        gpui::ViewElement::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_tone_helpers_track_semantic_tone() {
        let item = TimelineItem::new().success();
        assert_eq!(item.tone, Some(TimelineTone::Success));
        assert!(item.color.is_none());

        let custom = TimelineItem::new().success().color(gpui::red());
        assert_eq!(custom.tone, None);
        assert_eq!(custom.color, Some(gpui::red()));
    }
}
