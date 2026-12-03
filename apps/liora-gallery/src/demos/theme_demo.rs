use gpui::{AnyView, App, Context, Entity, Render, Window, div, prelude::*, px};
use liora_components::layout_helpers::{page, section};
use liora_components::{Button, Card, Input, Space, Tag, Text, Title};
use liora_core::{
    Config, FontLoadMode, FontLoadOptions, ThemeMode, code_font_family, load_app_fonts,
    ui_font_family,
};

pub fn render(cx: &mut App) -> AnyView {
    cx.new(|cx| ThemeDemo {
        font_path: cx.new(|cx| {
            Input::new(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("assets/fonts")
                    .display()
                    .to_string(),
                cx,
            )
            .placeholder("External font directory")
        }),
        font_report: "Font report: no load requested".to_string(),
    })
    .into()
}

struct ThemeDemo {
    font_path: Entity<Input>,
    font_report: String,
}

impl Render for ThemeDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let config = cx.global::<Config>();
        let theme = config.theme.clone();
        let mode = config.theme_mode;

        page(
            "Theme 主题系统",
            "验证 System / Light / Dark 三种主题模式下的语义色、表面、文字和交互状态。",
            Space::new()
                .vertical()
                .gap_lg()
                .child(section(
                    "当前模式",
                    "使用应用顶部的 System / Light / Dark 控件切换全局 Config；下方状态和语义色实时反映当前主题。",
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(Title::new(format!("{} · {}", mode.label(), theme.name)).h4())
                            .child(Text::new(format!("Theme mode: {}", mode.label())))
                            .child(Text::new(match mode {
                                ThemeMode::System => "System resolves through GPUI WindowAppearance and observes system changes.",
                                ThemeMode::Light => "Explicit light mode ignores later OS appearance changes.",
                                ThemeMode::Dark => "Explicit dark mode ignores later OS appearance changes.",
                            }))
                            .child(
                                Space::new()
                                    .wrap()
                                    .gap_sm()
                                    .child(Tag::new("System").round(true))
                                    .child(Tag::new("Light").success().round(true))
                                    .child(Tag::new("Dark").info().round(true)),
                            ),
                    ),
                ))
                .child(section(
                    "语义色与状态",
                    "这些色块使用主题 token，而不是写死浅色背景；暗色模式下 subtle 背景保持低透明度。",
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(color_row("Primary", theme.primary.base, theme.primary.hover, theme.primary.light_9))
                            .child(color_row("Info", theme.info.base, theme.info.hover, theme.info.light_9))
                            .child(color_row("Success", theme.success.base, theme.success.hover, theme.success.light_9))
                            .child(color_row("Warning", theme.warning.base, theme.warning.hover, theme.warning.light_9))
                            .child(color_row("Danger", theme.danger.base, theme.danger.hover, theme.danger.light_9)),
                    ),
                ))
                .child(section(
                    "交互状态",
                    "Button / surface / overlay 等控件应从主题推导 hover、pressed、disabled 和遮罩。",
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(
                                Space::new()
                                    .wrap()
                                    .gap_sm()
                                    .child(Button::new("Default"))
                                    .child(Button::new("Primary").primary())
                                    .child(Button::new("Secondary").primary().secondary())
                                    .child(Button::new("Danger").danger())
                                    .child(Button::new("Disabled").primary().disabled(true)),
                            )
                            .child(surface_sample(theme.neutral.text_3)),
                    ),
                ))
                .child(section(
                    "External fonts and fallback",
                    "Load a caller-selected local font directory; an unavailable source leaves the host fallback stack usable.",
                    Card::new(
                        Space::new()
                            .vertical()
                            .gap_md()
                            .child(self.font_path.clone())
                            .child(Button::new("Load external font directory").on_click(cx.listener(
                                |this, _, _, cx| {
                                    let path = this.font_path.read(cx).value().to_string();
                                    let report = load_app_fonts(
                                        cx,
                                        FontLoadOptions::new(FontLoadMode::External)
                                            .external_dir(path)
                                            .require_family("MiSans"),
                                    );
                                    this.font_report = format!(
                                        "Font report: loaded={} missing_dirs={} failures={} missing_families={}",
                                        report.loaded,
                                        report.missing_external_dirs.len(),
                                        report.failures.len(),
                                        report.missing_required_families.len(),
                                    );
                                    for failure in &report.failures {
                                        this.font_report.push_str(&format!(" | {}: {}", failure.source, failure.error));
                                    }
                                    cx.notify();
                                },
                            )))
                            .child(Text::new(self.font_report.clone()).wrap())
                            .child(Text::new(format!(
                                "Resolved UI: {} | Code: {}",
                                ui_font_family(cx).map_or_else(|| "system default".to_string(), |name| name.to_string()),
                                code_font_family(cx),
                            )).wrap())
                            .child(Text::new("Fallback sample: English 中文 🙂 012345"))
                            .child(Text::new("let answer = 42; // 中文 🙂").font_family(code_font_family(cx))),
                    ),
                )),
        )
    }
}

fn color_row(
    label: &'static str,
    base: gpui::Hsla,
    hover: gpui::Hsla,
    subtle: gpui::Hsla,
) -> impl IntoElement {
    Space::new()
        .gap_md()
        .wrap()
        .child(div().w(px(72.0)).child(Text::new(label).bold()))
        .child(color_chip("base", base))
        .child(color_chip("hover", hover))
        .child(color_chip("subtle", subtle))
}

fn color_chip(label: &'static str, color: gpui::Hsla) -> impl IntoElement {
    Space::new()
        .vertical()
        .gap_sm()
        .child(Text::new(label).size(px(12.0)))
        .child(
            div()
                .w(px(112.0))
                .h(px(44.0))
                .rounded_lg()
                .border_1()
                .border_color(color)
                .bg(color),
        )
}

fn surface_sample(tertiary: gpui::Hsla) -> impl IntoElement {
    div().rounded_lg().border_1().p_4().child(
        Space::new()
            .vertical()
            .gap_sm()
            .child(Text::new("Themed surface").bold())
            .child(Text::new("Readable tertiary text on the themed surface.").text_color(tertiary)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{AppContext, Element, TestAppContext, accesskit::Node};

    #[test]
    fn shared_theme_font_directory_keeps_name_separate_from_path_value() {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app
            .update(render)
            .downcast::<ThemeDemo>()
            .ok()
            .expect("the shared Theme factory returns ThemeDemo");
        let input = demo.read_with(&app, |demo, _| demo.font_path.clone());
        let initial = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets/fonts")
            .display()
            .to_string();
        assert_eq!(
            input.read_with(&app, |input, _| input.value().to_string()),
            initial
        );
        app.add_empty_window().update(|window, cx| {
            input.update(cx, |input, cx| {
                for value in [initial.as_str(), "", "/host/字体/fonts", ""] {
                    input.set_value(value, cx);
                    let element = input.render(window, cx).into_element();
                    assert_eq!(element.a11y_role(), Some(gpui::Role::TextInput));
                    let mut node = Node::new(element.a11y_role().unwrap());
                    element.write_a11y_info(&mut node);
                    assert_eq!(node.label(), Some("External font directory"));
                    assert_eq!(node.value(), Some(value));
                }
            });
        });
        app.quit();
    }
}
