use gpui::{AnyView, App, Context, Entity, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section};
use liora_components::{Card, InputTag, Space, toast_success};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| InputTagDemo {
        basic: cx
            .new(|cx| InputTag::new(vec!["Rust", "GPUI", "Liora"], cx).placeholder("Add skill")),
        limited: cx.new(|cx| {
            InputTag::new(vec!["Design", "Docs"], cx)
                .placeholder("Max 4")
                .max_tags(4)
                .on_change(|tags, _, _| toast_success!("{} tags", tags.len()))
        }),
        duplicates: cx.new(|cx| {
            InputTag::new(vec!["blue", "blue"], cx)
                .allow_duplicates(true)
                .placeholder("Duplicates allowed")
        }),
    })
    .into()
}

struct InputTagDemo {
    basic: Entity<InputTag>,
    limited: Entity<InputTag>,
    duplicates: Entity<InputTag>,
}

impl Render for InputTagDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "InputTag 标签输入",
            "在输入框中回车生成标签，支持删除、最大数量和重复项策略。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "基础用法",
                    "输入文本并按 Enter 添加标签。",
                    Card::new(self.basic.clone()),
                ))
                .child(section(
                    "数量限制",
                    // Demonstrate the keyboard path back to the editor after a removal.
                    "达到上限后暂停输入。可按 Tab 到标签的关闭按钮，按 Enter 或空格删除并继续输入。",
                    Card::new(self.limited.clone()),
                ))
                .child(section(
                    "允许重复",
                    "allow_duplicates(true) 适用于搜索 token 或原始标签记录。",
                    Card::new(self.duplicates.clone()),
                )),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendered_input_tag_demo_releases_all_controls_on_unmount() {
        struct Surface(AnyView);
        impl Render for Surface {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                self.0.clone()
            }
        }

        let mut app = gpui::TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.update(render).downcast::<InputTagDemo>().unwrap();
        let owners = demo.read_with(&app, |demo, _| {
            [
                demo.basic.downgrade(),
                demo.limited.downgrade(),
                demo.duplicates.downgrade(),
            ]
        });
        let handle = app.add_window(move |_, _| Surface(demo.into()));
        let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| window.draw(cx));
        window.update(|window, _| window.remove_window());
        drop(window);
        app.run_until_parked();

        assert!(owners.iter().all(|owner| owner.upgrade().is_none()));
        app.quit();
    }
}
