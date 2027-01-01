use gpui::{AnyElement, AnyView, App, Context, Render, Window, prelude::*, px};
use liora_components::layout_helpers::{page, section, showcase_card_wide, showcase_stack};
use liora_components::{SearchableListItem, SearchableListPanel, Space, Text};
use liora_core::Config;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(SearchableListDemo::new).into()
}

impl SearchableListDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let owner = cx.weak_entity();
        Self {
            basic: cx.new(|cx| {
                // Keep the viewport shorter than the grouped rows so End exercises scrolling.
                SearchableListPanel::new(component_items(), cx)
                    .max_height(px(172.0))
                    .selected("select-search")
                    .item_height(px(48.0))
                    .width(px(520.0))
                    .placeholder("Search components...")
                    .on_select(move |item, _, cx| {
                        let _ = owner.update(cx, |this, cx| {
                            this.selected = Some(item.value);
                            cx.notify();
                        });
                    })
            }),
            filtered: cx.new(|cx| {
                SearchableListPanel::new(component_items(), cx)
                    .selected_values(vec!["status-bar", "dock-layout"])
                    .item_height(px(48.0))
                    .width(px(520.0))
                    .placeholder("Type shell, input, button...")
            }),
            limited: cx.new(|cx| {
                SearchableListPanel::new(component_items(), cx)
                    .max_items(2)
                    .item_height(px(48.0))
                    .width(px(520.0))
                    .placeholder("Search limited results...")
            }),
            empty: cx.new(|cx| {
                SearchableListPanel::new(component_items(), cx)
                    .empty_text("No component found")
                    .background(cx.global::<Config>().theme.neutral.hover.opacity(0.5))
                    .item_height(px(48.0))
                    .width(px(520.0))
                    .placeholder("Try a missing keyword...")
            }),
            selected: None,
        }
    }
}

struct SearchableListDemo {
    basic: gpui::Entity<SearchableListPanel>,
    filtered: gpui::Entity<SearchableListPanel>,
    limited: gpui::Entity<SearchableListPanel>,
    empty: gpui::Entity<SearchableListPanel>,
    selected: Option<gpui::SharedString>,
}

fn component_items() -> Vec<SearchableListItem> {
    vec![
        SearchableListItem::labeled("button", "Button")
            .description("Primary actions and loading states")
            .group("Basic"),
        SearchableListItem::labeled("input", "Input")
            .description("Text entry with prefix/suffix slots")
            .group("Basic"),
        SearchableListItem::labeled("select-search", "Select::searchable")
            .description("Searchable select with grouped options")
            .group("Input"),
        SearchableListItem::labeled("status-bar", "StatusBar")
            .description("Desktop shell status strip")
            .group("Shell"),
        SearchableListItem::labeled("dock-layout", "DockLayout")
            .description("Panel docking and split regions")
            .group("Shell")
            .disabled(true),
    ]
}

fn list_card(title: &'static str, detail: &'static str, body: AnyElement) -> AnyElement {
    showcase_card_wide(title, detail, body).into_any_element()
}

impl Render for SearchableListDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "SearchableList 可搜索列表",
            "通用过滤列表底座，统一 value/label/description/group/disabled/selected 等选项能力，供 Select::searchable、命令面板和设置页复用。",
            Space::new().vertical().gap_xl().child(section(
                "SearchableList showcase",
                "过滤、分组、限制和空态按场景纵向展示，避免多列表并排挤压导致阅读和交互混乱。",
                showcase_stack(vec![
                    list_card(
                        "All components",
                        "输入查询后从顶部显示结果。按 ↓ 进入结果，再按 End 滚到最后一条可用项。",
                        Space::new()
                            .vertical()
                            .child(self.basic.clone())
                            .child(Text::new(format!(
                                "Selected: [{}]",
                                self.selected.as_deref().unwrap_or("")
                            )))
                            .into_any_element(),
                    ),
                    list_card(
                        "Query: shell",
                        "可命中 value、label、description 或 group。",
                        self.filtered.clone().into_any_element(),
                    ),
                    list_card(
                        "Limited",
                        "只展示前 2 个匹配项。",
                        self.limited.clone().into_any_element(),
                    ),
                    list_card(
                        "Empty",
                        "无匹配项时渲染轻量空态。",
                        self.empty.clone().into_any_element(),
                    ),
                ]),
            )),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Focusable;
    struct Page(gpui::Entity<SearchableListDemo>);
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            gpui::div().size_full().child(self.0.clone())
        }
    }

    #[gpui::test]
    fn searchable_list_gallery_keyboard_updates_real_selected_output(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(liora_components::init_liora);
        let demo = cx.new(SearchableListDemo::new);
        let root = demo.clone();
        let handle = cx.add_window(move |_, _| Page(root));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), cx);
        window.update(|window, cx| window.draw(cx));
        let panel = demo.read_with(cx, |demo, _| demo.basic.clone());
        window.update(|window, cx| window.focus(&panel.read(cx).focus_handle(cx), cx));
        for key in ["down", "end", "enter"] {
            window.simulate_keystrokes(key);
            window.update(|window, cx| window.draw(cx));
        }
        assert_eq!(
            demo.read_with(cx, |demo, _| demo.selected.clone())
                .as_deref(),
            Some("status-bar")
        );
    }
}
