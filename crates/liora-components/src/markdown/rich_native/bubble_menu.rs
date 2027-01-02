//! Floating contextual formatting Bubble Menu for [`super::MarkdownEditor`].
//!
//! Inspired by MarkVerse and Typora, selecting text inside Rich mode surfaces
//! a compact Liquid Glass capsule directly above the selection with live
//! active-mark highlights (`Bold`, `Italic`, `Strikethrough`, `Code`,
//! `Highlight`) that execute single-undoable [`Command::Inline`] edits without
//! moving the page or losing selection.

use super::*;
use gpui::{MouseButton, px};
use liora_core::Config;
use liora_icons::Icon;
use liora_icons_lucide::IconName;
use liora_theme::GlassSurfaceKind;

fn has_surrounding_marker(source: &str, range: &Range<usize>, marker: &str) -> bool {
    range.start >= marker.len()
        && source.get(range.start - marker.len()..range.start) == Some(marker)
        && source.get(range.end..range.end + marker.len()) == Some(marker)
}

impl MarkdownEditor {
    /// Renders the contextual Liquid Glass selection Bubble Menu when a single-line
    /// range selection is active in [`MarkdownEditMode::Rich`].
    pub(super) fn bubble_menu(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.mode != MarkdownEditMode::Rich
            || self.dragging
            || self.composition
            || self.slash_range().is_some()
        {
            return None;
        }
        let selection = self.engine.selection();
        if selection.is_empty() {
            return None;
        }
        let range = selection.range();
        let source = self.engine.source();
        let selected_slice = source.get(range.clone())?;
        if selected_slice.is_empty() || selected_slice.contains(['\n', '\r']) {
            return None;
        }

        // Compute the anchor position from the painted layout of the active block.
        let viewport = self.list.viewport_bounds();
        let (block_id, start_display) = self.engine.display_position(range.start)?;
        let (_, end_display) = self
            .engine
            .display_position(range.end)
            .filter(|(id, _)| *id == block_id)
            .unwrap_or((block_id, start_display));
        let layout = self.layouts.get(&block_id)?;
        let sel_bounds =
            layout.range_bounds(start_display.min(end_display)..start_display.max(end_display));

        let bubble_w = px(228.0);
        let bubble_h = px(34.0);
        let rel_center_x = sel_bounds.left() + sel_bounds.size.width / 2.0 - viewport.left();
        let max_left = (viewport.size.width - bubble_w - px(8.0)).max(px(8.0));
        let left = (rel_center_x - bubble_w / 2.0).clamp(px(8.0), max_left);

        let above = sel_bounds.top() - viewport.top() - bubble_h - px(8.0);
        let top = if above >= px(6.0) {
            above
        } else {
            let max_top = (viewport.size.height - bubble_h - px(6.0)).max(px(6.0));
            (sel_bounds.bottom() - viewport.top() + px(8.0)).min(max_top)
        };

        let theme = cx.global::<Config>().theme.clone();
        let glass = theme.glass_surface(GlassSurfaceKind::Popover);

        let actions: [(&'static str, &'static str, IconName, &'static str); 5] = [
            ("bold", "加粗 (Bold)", IconName::Bold, "**"),
            ("italic", "斜体 (Italic)", IconName::Italic, "*"),
            ("strike", "删除线 (Strike)", IconName::Strikethrough, "~~"),
            ("code", "行内代码 (Code)", IconName::Code, "`"),
            ("highlight", "高亮 (Highlight)", IconName::Highlighter, "=="),
        ];

        let mut bar = div()
            .id(SharedString::from(format!("{}-bubble-menu", self.id)))
            .absolute()
            .left(left)
            .top(top)
            .h(bubble_h)
            .px(px(5.0))
            .rounded(px(glass.radius))
            .bg(glass.background)
            .border_1()
            .border_color(glass.border)
            .shadow(glass.shadows)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(2.0))
            .aria_label("Inline formatting toolbar")
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        for (key, label, icon_name, marker) in actions {
            let active = has_surrounding_marker(source, &range, marker);
            let weak = cx.weak_entity();
            bar = bar.child(
                div()
                    .id(SharedString::from(format!("{}-bubble-{key}", self.id)))
                    .w(px(30.0))
                    .h(px(26.0))
                    .rounded(px(theme.radius.sm))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .aria_label(label)
                    .when(active, |s| {
                        s.bg(theme.primary.base.opacity(0.18))
                            .border_1()
                            .border_color(theme.primary.base.opacity(0.45))
                    })
                    .when(!active, |s| s.hover(|h| h.bg(theme.neutral.hover)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |event, window, cx| {
                        if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                        {
                            let _ = weak.update(cx, |editor, cx| {
                                editor.execute(Command::Inline(marker), cx);
                                window.focus(&editor.focus_handle(cx), cx);
                            });
                        }
                    })
                    .child(Icon::new(icon_name).size(px(14.0)).color(if active {
                        theme.primary.base
                    } else {
                        theme.neutral.text_1
                    })),
            );
        }

        // Compact separator + quick Quote block toggle
        let weak_quote = cx.weak_entity();
        bar = bar
            .child(div().w(px(1.0)).h(px(16.0)).mx(px(2.0)).bg(theme.neutral.divider))
            .child(
                div()
                    .id(SharedString::from(format!("{}-bubble-quote", self.id)))
                    .w(px(30.0))
                    .h(px(26.0))
                    .rounded(px(theme.radius.sm))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .aria_label("引用块 (Quote)")
                    .hover(|h| h.bg(theme.neutral.hover))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |event, window, cx| {
                        if matches!(event, gpui::ClickEvent::Mouse(click) if click.up.button == MouseButton::Left)
                        {
                            let _ = weak_quote.update(cx, |editor, cx| {
                                editor.execute(Command::Block("quote"), cx);
                                window.focus(&editor.focus_handle(cx), cx);
                            });
                        }
                    })
                    .child(
                        Icon::new(IconName::Quote)
                            .size(px(14.0))
                            .color(theme.neutral.text_2),
                    ),
            );

        Some(bar.into_any_element())
    }
}
