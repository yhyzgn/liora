use gpui::{App, Context, Entity, IntoElement, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section};
use liora_components::{
    CodeBlock, CodeHighlighter, CodeLanguage, CodeTheme, Divider, Space, toast_success,
};

pub fn render(cx: &mut App) -> Entity<CodeBlockDemo> {
    cx.new(|_| CodeBlockDemo)
}

pub struct CodeBlockDemo;

impl Render for CodeBlockDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        page(
            "CodeBlock 代码块",
            "原生代码高亮显示，支持语言指定、命名主题、高亮后端抽象、格式指定和复制。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "Rust 高亮 + 复制",
                    "显示语言标签并提供复制按钮，内容在容器内横向滚动。",
                    CodeBlock::new(RUST_SAMPLE)
                        .rust()
                        .selectable(true)
                        .on_copy(|_, _, _| {
                            toast_success!("复制成功");
                        }),
                ))
                .child(Divider::new())
                .child(section(
                    "JSON / Shell",
                    "可以通过 language(...) 或便捷方法指定语言。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(CodeBlock::new(JSON_SAMPLE).language(CodeLanguage::Json))
                        .child(CodeBlock::new(SHELL_SAMPLE).shell()),
                ))
                .child(Divider::new())
                .child(section(
                    "主题切换",
                    "默认 auto_theme() 跟随 Liora 全局主题，也可以显式指定 Liora / GitHub / One Dark / Nord / Dracula 等主题。",
                    Space::new()
                        .vertical()
                        .gap_md()
                        .child(CodeBlock::new(RUST_SAMPLE).rust().light_theme())
                        .child(CodeBlock::new(RUST_SAMPLE).rust().dark_theme())
                        .child(CodeBlock::new(TOML_SAMPLE).toml().theme(CodeTheme::GitHubLight))
                        .child(CodeBlock::new(JSON_SAMPLE).json().github_dark_theme())
                        .child(CodeBlock::new(RUST_SAMPLE).rust().one_dark_theme())
                        .child(CodeBlock::new(SHELL_SAMPLE).shell().nord_theme())
                        .child(CodeBlock::new(RUST_SAMPLE).rust().dracula_theme())
                        .child(
                            CodeBlock::new(TOML_SAMPLE)
                                .toml()
                                .highlighter(CodeHighlighter::Syntect)
                                .theme(CodeTheme::Auto),
                        ),
                ))
                .child(Divider::new())
                .child(section(
                    "Inline 格式",
                    "同一个控件也可作为行内代码样式使用。",
                    Space::new()
                        .wrap()
                        .gap_sm()
                        .child(CodeBlock::new("cargo run -p liora-gallery").shell().inline()),
                )),
        )
    }
}

const RUST_SAMPLE: &str = r#"pub fn render_markdown(md: &str) -> AnyElement {
    CodeBlock::new(md)
        .language("rust")
        .copyable(true)
        .into_any_element()
}
"#;

const JSON_SAMPLE: &str = r#"{
  "name": "liora",
  "native": true,
  "phase": 8
}"#;

const TOML_SAMPLE: &str = r#"[code_block]
theme = "auto"
copyable = true
"#;

const SHELL_SAMPLE: &str = r#"# build and run docs
cargo check -p liora-components
cargo run -p liora-docs
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{ClipboardItem, FocusHandle, TestAppContext, VisualTestContext, div};

    struct CopyCaller {
        page: Entity<CodeBlockDemo>,
        before: FocusHandle,
    }

    impl Render for CopyCaller {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .on_key_down(|event, window, cx| {
                    if event.keystroke.key == "tab" {
                        window.focus_next(cx);
                    }
                })
                .child(
                    div()
                        .id("code-block-caller-before")
                        .track_focus(&self.before)
                        .h_4(),
                )
                .child(self.page.clone())
        }
    }

    #[test]
    fn gallery_first_code_block_copies_shipped_rust_sample_after_tab()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let before = app.update(|cx| cx.focus_handle().tab_stop(true));
        let page = app.update(render);
        let initial_focus = before.clone();
        let handle = app.add_window(move |_, _| CopyCaller { page, before });
        let mut window = VisualTestContext::from_window(handle.into(), &app);
        window.update(|window, cx| {
            window.draw(cx);
            initial_focus.focus(window, cx);
            cx.write_clipboard(
                gpui::ClipboardKind::Standard,
                ClipboardItem::new_string("sentinel".into()),
            );
        });
        window.simulate_keystrokes("tab");
        window.update(|window, _| assert!(!initial_focus.is_focused(window)));
        window.simulate_event(gpui::KeyDownEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
            is_held: false,
            prefer_character_input: false,
        });
        window.update(|window, cx| -> Result<(), Box<dyn std::error::Error>> {
            assert_eq!(
                cx.read_clipboard(gpui::ClipboardKind::Standard)
                    .and_then(|item| item.text())
                    .as_deref(),
                Some("sentinel"),
                "key-down alone must not copy"
            );
            let keystroke = gpui::Keystroke::parse_with_os("enter", cx.platform_info().os)?;
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            assert_eq!(
                cx.read_clipboard(gpui::ClipboardKind::Standard)
                    .and_then(|item| item.text())
                    .as_deref(),
                Some(RUST_SAMPLE)
            );
            Ok(())
        })?;
        app.quit();
        Ok(())
    }
}
