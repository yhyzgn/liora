//! Basic `VirtualizedList` snippet used by Liora Docs.
//! Visible and nearby rows progressively replace the initial height estimates.

use gpui::{App, Entity, div, prelude::*, px};
use liora_components::{Space, Tag, Text, VirtualizedList};
use liora_core::Config;

pub fn build_virtualized_list(cx: &mut App) -> Entity<VirtualizedList> {
    cx.new(|cx| {
        let mut list = VirtualizedList::new(1_000, cx, |index, _window, cx| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .p_3()
                .rounded(px(8.0))
                .border_1()
                .border_color(cx.global::<Config>().theme.neutral.border)
                .child(
                    Space::new()
                        .vertical()
                        .gap_xs()
                        .child(Text::new(format!("Row #{:04}", index + 1)).bold())
                        .child(Text::new("Rendered inside the native virtual viewport.")),
                )
                .child(Tag::new(if index % 2 == 0 { "even" } else { "odd" }).info())
                .into_any_element()
        });

        // Give the virtual viewport a bounded height and comfortable item gaps.
        list.set_height(Some(px(320.0)));
        list.set_item_spacing(px(12.0));
        list.set_overdraw(px(96.));
        list.list_state()
            .with_uniform_item_height(px(88.))
            .set_scroll_handler(|_, _, cx| cx.stop_propagation());
        list
    })
}
