//! Layout Helpers module.
//!
//! This public module implements the Liora shared demo/documentation layout helpers built from public components. It keeps the reusable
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

use crate::{Card, Paragraph, Space, Title};
use gpui::{AnyElement, IntoElement, px};

/// Performs the page operation used by this component.
pub fn page(
    title: &'static str,
    description: &'static str,
    body: impl IntoElement,
) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_xl()
        .child(header(title, description))
        .child(body)
}

/// Renders a consistent demo/documentation showcase card for compact component examples.
/// Sibling showcase titles must be distinct within their parent identity scope.
pub fn showcase_card(
    title: &'static str,
    description: &'static str,
    body: impl IntoElement,
) -> impl IntoElement {
    Card::new(
        Space::new()
            .vertical()
            .gap_md()
            .child(header(title, description))
            .child(body),
    )
    .id(title)
    .width(px(360.0))
    .no_shadow()
}

/// Renders a consistent demo/documentation showcase card for wide component examples.
/// Sibling showcase titles must be distinct within their parent identity scope.
pub fn showcase_card_wide(
    title: &'static str,
    description: &'static str,
    body: impl IntoElement,
) -> impl IntoElement {
    Card::new(
        Space::new()
            .vertical()
            .gap_md()
            .child(header(title, description))
            .child(body),
    )
    .id(title)
    .full_width()
    .no_shadow()
}

/// Renders a wrapping grid of demo/documentation showcase cards with stable spacing.
pub fn showcase_grid(children: Vec<AnyElement>) -> impl IntoElement {
    Space::new()
        .wrap()
        .gap_lg()
        .align_start()
        .children(children)
}

/// Renders a single-column stack of wide demo/documentation showcase cards.
pub fn showcase_stack(children: Vec<AnyElement>) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_lg()
        .align_start()
        .children(children)
}

/// Performs the section operation used by this component.
pub fn section(
    title: &'static str,
    description: &'static str,
    body: impl IntoElement,
) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_md()
        .child(header(title, description))
        .child(body)
}

/// Performs the header operation used by this component.
pub fn header(title: &'static str, description: &'static str) -> impl IntoElement {
    // Use stateless Title::label so static showcase headings do not allocate
    // text-selection state on every render.
    Space::new()
        .vertical()
        .gap_xs()
        .child(Title::label(title).h3())
        .child(Paragraph::with_text(description))
}

/// Performs the row operation used by this component.
pub fn row(children: Vec<impl IntoElement>) -> impl IntoElement {
    Space::new().wrap().gap_lg().children(children)
}

/// Applies the predefined row md sizing preset.
pub fn row_md(children: Vec<impl IntoElement>) -> impl IntoElement {
    Space::new().wrap().gap_md().children(children)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::prelude::*;
    use std::{cell::Cell, rc::Rc};

    #[gpui::test]
    fn row_md_reflows_at_constrained_width(cx: &mut gpui::TestAppContext) {
        let mut window = cx.add_empty_window();
        let mut measure = |width| {
            let first_bounds = Rc::new(Cell::new(None));
            let second_bounds = Rc::new(Cell::new(None));
            let first = first_bounds.clone();
            let second = second_bounds.clone();
            window.draw(
                gpui::point(px(0.0), px(0.0)),
                gpui::size(width, px(200.0)),
                |_, _| {
                    row_md(vec![
                        gpui::canvas(move |bounds, _, _| first.set(Some(bounds)), |_, _, _, _| {})
                            .w(px(40.0))
                            .h(px(20.0))
                            .flex_none()
                            .into_any_element(),
                        gpui::canvas(
                            move |bounds, _, _| second.set(Some(bounds)),
                            |_, _, _, _| {},
                        )
                        .w(px(40.0))
                        .h(px(20.0))
                        .flex_none()
                        .into_any_element(),
                    ])
                    .into_any_element()
                },
            );
            (first_bounds.get().unwrap(), second_bounds.get().unwrap())
        };

        let wide = measure(px(200.0));
        assert_eq!(wide.0.top(), wide.1.top());
        let gap = wide.1.left() - wide.0.right();
        assert!(gap > px(0.0));

        let narrow = measure(px(60.0));
        assert_eq!(narrow.0.size, wide.0.size);
        assert_eq!(narrow.1.size, wide.1.size);
        assert_eq!(narrow.1.left(), narrow.0.left());
        assert_eq!(narrow.1.top() - narrow.0.bottom(), gap);
        assert_eq!(measure(px(200.0)), wide);
    }
}
