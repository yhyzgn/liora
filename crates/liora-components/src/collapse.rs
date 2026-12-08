//! Collapse module.
//!
//! This public module implements the Liora collapsible disclosure panel and accordion component. It keeps the reusable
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

use gpui::{AnyElement, Context, IntoElement, SharedString, Window};
use liora_core::unique_id;
use std::collections::HashSet;
use std::sync::Arc;

mod render;

#[cfg(test)]
mod interaction_tests;

/// Data model used by collapse item rendering.
pub struct CollapseItem {
    /// Display name shown to users for this item.
    pub name: SharedString,
    /// Primary heading or title text displayed by the component.
    pub title: SharedString,
    /// Content rendered inside the component body.
    pub content: Arc<dyn Fn(&mut Window, &mut Context<Collapse>) -> AnyElement + 'static>,
}

/// Fluent native GPUI component for rendering Liora collapse.
pub struct Collapse {
    items: Vec<CollapseItem>,
    active_names: HashSet<SharedString>,
    accordion: bool,
    id: SharedString,
}

impl Collapse {
    /// Creates `Collapse` with default theme-driven styling and no optional callbacks attached.
    pub fn new() -> Self {
        Self {
            items: vec![],
            active_names: HashSet::new(),
            accordion: false,
            id: unique_id("collapse"),
        }
    }

    /// Sets the accordion value used by the component.
    pub fn accordion(mut self) -> Self {
        self.accordion = true;
        self
    }

    /// Assigns a stable element id used by GPUI state, hit testing, and automated interaction tests.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Performs the item operation used by this component.
    pub fn item<F, E>(
        mut self,
        name: impl Into<SharedString>,
        title: impl Into<SharedString>,
        f: F,
    ) -> Self
    where
        F: Fn(&mut Window, &mut Context<Self>) -> E + 'static,
        E: IntoElement,
    {
        self.items.push(CollapseItem {
            name: name.into(),
            title: title.into(),
            content: Arc::new(move |window, cx| f(window, cx).into_any_element()),
        });
        self
    }

    fn toggle(&mut self, name: SharedString, cx: &mut Context<Self>) {
        if self.active_names.contains(&name) {
            self.active_names.remove(&name);
        } else {
            if self.accordion {
                self.active_names.clear();
            }
            self.active_names.insert(name);
        }
        cx.notify();
    }
}
