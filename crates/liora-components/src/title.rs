//! Title module.
//!
//! This public module implements the Liora selectable heading/title component. It keeps the reusable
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

use crate::selectable_text::SelectionScope;
use crate::{SelectableText, SelectableTextOptions, SelectableTextWrap};
use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, ViewElement as Component, Window,
    prelude::*, px,
};
use liora_core::{Config, LocalizedText, ui_font_family};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    panic::Location,
};

/// Fluent native GPUI component for rendering Liora title.
pub struct Title {
    content: LocalizedText,
    level: u8,
    selectable: bool,
    id: ElementId,
    selection_scope: Option<(SelectionScope, usize, SharedString)>,
}

fn default_title_id(seed: &str, location: &Location<'_>) -> SharedString {
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    format!(
        "title-{}:{}:{}-{:016x}",
        location.file(),
        location.line(),
        location.column(),
        hasher.finish()
    )
    .into()
}

impl Title {
    /// Creates `Title` initialized from the supplied content.
    #[track_caller]
    pub fn new(content: impl Into<LocalizedText>) -> Self {
        let content = content.into();
        let id = default_title_id(content.stable_seed(), Location::caller());
        Self::build(content, ElementId::Name(id), true)
    }

    /// Creates a static label without hashing its content or allocating selection state.
    /// The call site identifies it for accessibility. Set a distinct ID for siblings in a loop.
    #[track_caller]
    pub fn label(content: impl Into<LocalizedText>) -> Self {
        Self::build(content.into(), Location::caller().into(), false)
    }

    fn build(content: LocalizedText, id: ElementId, selectable: bool) -> Self {
        Self {
            content,
            level: 1,
            selectable,
            id,
            selection_scope: None,
        }
    }

    /// Sets the h1 value used by the component.
    pub fn h1(mut self) -> Self {
        self.level = 1;
        self
    }
    /// Sets the h2 value used by the component.
    pub fn h2(mut self) -> Self {
        self.level = 2;
        self
    }
    /// Sets the h3 value used by the component.
    pub fn h3(mut self) -> Self {
        self.level = 3;
        self
    }
    /// Sets the h4 value used by the component.
    pub fn h4(mut self) -> Self {
        self.level = 4;
        self
    }
    /// Sets the h5 value used by the component.
    pub fn h5(mut self) -> Self {
        self.level = 5;
        self
    }
    /// Sets the h6 value used by the component.
    pub fn h6(mut self) -> Self {
        self.level = 6;
        self
    }

    /// Toggles whether the rendered text can be selected.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub(crate) fn in_selection_scope(
        mut self,
        scope: Option<SelectionScope>,
        order: usize,
        separator: SharedString,
    ) -> Self {
        self.selection_scope = scope.map(|scope| (scope, order, separator));
        self
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = ElementId::Name(id.into());
        self
    }

    /// Registers GPUI key bindings required for keyboard interaction.
    pub fn register_key_bindings(cx: &mut App) {
        SelectableText::register_key_bindings(cx);
    }

    fn render_with_theme(
        self,
        theme: &liora_theme::Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let (size, weight) = match self.level {
            1 => (theme.font_size.xl + 4.0, gpui::FontWeight::BOLD),
            2 => (theme.font_size.xl, gpui::FontWeight::BOLD),
            3 => (theme.font_size.lg + 2.0, gpui::FontWeight::BOLD),
            4 => (theme.font_size.lg, gpui::FontWeight::BOLD),
            5 => (theme.font_size.md, gpui::FontWeight::BOLD),
            _ => (theme.font_size.sm, gpui::FontWeight::BOLD),
        };

        let font_size = px(size);
        let line_height = font_size * 1.35;
        let text_color = theme.neutral.text_1;

        // Preserve a local family override and the parent’s glyph fallbacks in both paths.
        let inherited = window.text_style();
        let ui_family = if inherited.font_family == gpui::Font::default().family {
            ui_font_family(cx)
        } else {
            None
        };

        if self.selectable {
            // Match GPUI static text so enabling selection does not move the baseline.
            let line_height = window.pixel_snap(line_height);
            let mut style = inherited;
            style.color = text_color;
            style.font_size = font_size.into();
            style.line_height = line_height.into();
            style.font_weight = weight;
            style.white_space = gpui::WhiteSpace::Normal;
            if let Some(family) = ui_family.clone() {
                style.font_family = family;
            }
            let content = self.content.resolve(cx);
            let options = SelectableTextOptions {
                id: self.id,
                runs: vec![style.to_run(content.len())],
                text: content,
                font_size,
                line_height,
                text_color,
                wrap: SelectableTextWrap::Normal,
                key_context: "SelectableText",
                fill_width: true,
                font_family: ui_family,
                text_align: gpui::TextAlign::Left,
            };
            return SelectableText::view_heading(
                options,
                self.selection_scope,
                self.level,
                window,
                cx,
            );
        }

        let content = self.content.resolve(cx);
        let mut title = gpui::div()
            .id(self.id)
            .role(gpui::Role::Heading)
            .aria_label(content.clone())
            .aria_level(self.level as usize)
            .text_size(font_size)
            .line_height(line_height)
            .font_weight(weight)
            .text_color(text_color)
            .child(content);

        if let Some(family) = ui_family {
            title = title.font_family(family);
        }

        title.into_any_element()
    }
}

impl RenderOnce for Title {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.global::<Config>().theme.clone();
        self.render_with_theme(&theme, _window, cx)
    }
}

impl IntoElement for Title {
    type Element = Component<Self>;
    fn into_element(self) -> Self::Element {
        Component::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_defaults_to_mouse_selectable() {
        assert!(Title::new("Selectable title").selectable);
    }
}
