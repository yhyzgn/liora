use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*};
use liora_components::{Link, Space, Text, Title};
use liora_icons_lucide::IconName;

#[path = "../../../liora-docs/content/snippets/link/keyboard.rs"]
mod keyboard_example;

pub fn render(cx: &mut App) -> Entity<LinkDemo> {
    cx.new(|_| LinkDemo { row_clicks: 0 })
}

pub struct LinkDemo {
    row_clicks: usize,
}

impl Render for LinkDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Space::new()
            .vertical()
            .gap_md()
            .child(hdr("Variants 类型"))
            .child(row(vec![
                Link::new("Default").href("https://github.com"),
                Link::new("Primary").primary().href("https://github.com"),
                Link::new("Success").success().href("https://github.com"),
                Link::new("Warning").warning().href("https://github.com"),
                Link::new("Danger").danger().href("https://github.com"),
                Link::new("Info")
                    .info()
                    .href("https://github.com".to_string()),
            ]))
            .child(hdr("Underline 下划线"))
            .child(row(vec![
                Link::new("With underline").href("https://github.com"),
                Link::new("No underline")
                    .underline(false)
                    .href("https://github.com"),
            ]))
            .child(hdr("Disabled 禁用"))
            .child(row(vec![
                Link::new("Disabled")
                    .disabled(true)
                    .href("https://github.com"),
            ]))
            .child(hdr("Icons 图标"))
            .child(row(vec![
                Link::new("GitHub")
                    .icon_start(IconName::ExternalLink)
                    .href("https://github.com"),
                Link::new("Home")
                    .icon_start(IconName::House)
                    .href("https://example.com"),
            ]))
            .child(hdr("Keyboard 键盘"))
            // A click on a nested link must not trigger the row's own action.
            .child(
                div()
                    .id("link-parent-row")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.row_clicks += 1;
                        cx.notify();
                    }))
                    .child(keyboard_example::keyboard_links()),
            )
            .child(Text::new(format!(
                "外层行点击 {} 次。点击行内空白处计数，打开链接不会计数。",
                self.row_clicks
            )))
    }
}

fn hdr(s: &str) -> impl IntoElement {
    Title::new(s.to_string()).h3()
}

fn row(elements: Vec<impl IntoElement>) -> impl IntoElement {
    Space::new().wrap().gap_lg().children(elements)
}
