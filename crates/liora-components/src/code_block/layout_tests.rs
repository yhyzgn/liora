use super::*;
use std::error::Error;

struct LayoutPage {
    code: SharedString,
    selectable: bool,
    scoped: bool,
    ready: bool,
    theme: liora_theme::Theme,
    measurement_error: Option<String>,
}

impl Render for LayoutPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let code_theme = resolve_code_theme(CodeTheme::Auto, theme);
        let selection_scope = self.scoped.then(|| {
            (
                SelectableText::selection_scope("layout-scope", window, cx),
                0,
                SharedString::from("\n"),
            )
        });
        let content = if self.ready {
            render_code_content(
                "layout-regression-code".into(),
                self.code.clone(),
                CodeLanguage::Rust,
                CodeHighlighter::Syntect,
                code_theme,
                self.selectable,
                theme,
                &SharedString::from("Monospace"),
                None,
                selection_scope,
                window,
                cx,
            )
        } else {
            match render_code_placeholder(
                self.code.clone(),
                code_theme,
                theme,
                &SharedString::from("Monospace"),
                None,
                self.selectable && selection_scope.is_some(),
                window,
            ) {
                Ok(placeholder) => placeholder,
                Err(error) => {
                    self.measurement_error = Some(error);
                    div().into_any_element()
                }
            }
        };
        div()
            .w(px(360.0))
            .child(
                div()
                    .id("layout-regression-scroll")
                    .overflow_x_scroll()
                    .p_4()
                    .bg(code_surface(code_theme))
                    .child(content)
                    .debug_selector(|| "layout-regression-body".to_owned()),
            )
            .child(
                div()
                    .h(px(8.0))
                    .debug_selector(|| "layout-regression-following".to_owned()),
            )
    }
}

fn draw_geometry(
    window: &mut gpui::VisualTestContext,
) -> Result<(Bounds<Pixels>, Bounds<Pixels>), Box<dyn Error>> {
    window.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    Ok((
        window
            .debug_bounds("layout-regression-body")
            .ok_or("code body layout bounds missing")?,
        window
            .debug_bounds("layout-regression-following")
            .ok_or("following element layout bounds missing")?,
    ))
}

fn content_cases() -> Vec<(&'static str, String)> {
    let lines = |count| {
        (0..count)
            .map(|index| format!("let value_{index} = {index};"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    vec![
        ("empty", String::new()),
        ("one-line", "let value = 1;".to_owned()),
        ("six-lines", lines(6)),
        ("seven-lines", lines(7)),
        ("twelve-lines", lines(12)),
        ("trailing-blank-lines", "let value = 1;\n\n\n".to_owned()),
        ("crlf", "let value = 1;\r\nlet next = 2;\r\n".to_owned()),
        (
            "unicode-long-line-trailing-newline",
            format!("// 中文 🦀 ' ; {}\nlet value = 1;\n", "long ".repeat(40)),
        ),
    ]
}

fn compare_geometry(
    code: &str,
    selectable: bool,
    scoped: bool,
    theme: &liora_theme::Theme,
) -> Result<Option<String>, Box<dyn Error>> {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let handle = app.add_window(|_, _| LayoutPage {
        code: code.to_owned().into(),
        selectable,
        scoped,
        ready: false,
        theme: theme.clone(),
        measurement_error: None,
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    let (placeholder, before) = draw_geometry(&mut window)?;
    if let Some(error) = handle.read_with(&window, |page, _| page.measurement_error.clone())? {
        return Err(error.into());
    }
    handle.update(&mut window, |page, _, cx| {
        page.ready = true;
        cx.notify();
    })?;
    let (ready, after) = draw_geometry(&mut window)?;
    app.quit();
    assert!(placeholder.size.height > px(0.0) && ready.size.height > px(0.0));
    let height_delta = ready.size.height - placeholder.size.height;
    let following_delta = after.top() - before.top();
    let tolerance = px(0.0);
    Ok((height_delta > tolerance || height_delta < -tolerance
        || following_delta > tolerance || following_delta < -tolerance
        || placeholder.size.width != ready.size.width || placeholder.origin != ready.origin)
        .then(|| format!("placeholder={placeholder:?}, ready={ready:?}, following_before={before:?}, following_after={after:?}")))
}

struct PublicPage {
    code: SharedString,
    selectable: bool,
    scoped: bool,
}

impl Render for PublicPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scope = self
            .scoped
            .then(|| SelectableText::selection_scope("public-scope", window, cx));
        div()
            .w(px(360.0))
            .child(
                div()
                    .child(
                        CodeBlock::new(self.code.clone())
                            .id("public-code")
                            .language(CodeLanguage::Rust)
                            .selectable(self.selectable)
                            .in_selection_scope(scope, 0, "\n".into()),
                    )
                    .debug_selector(|| "layout-regression-body".to_owned()),
            )
            .child(
                div()
                    .h(px(8.0))
                    .debug_selector(|| "layout-regression-following".to_owned()),
            )
    }
}

fn cache_public_content(page: &PublicPage, cx: &mut App) {
    let theme = &cx.global::<Config>().theme;
    let family = code_font_family(cx);
    cached_highlight_runs(
        page.code.as_ref(),
        CodeLanguage::Rust,
        CodeHighlighter::Syntect,
        resolve_code_theme(CodeTheme::Auto, theme),
        theme,
        &family,
        code_font_weight(cx),
        true,
    );
}

fn compare_public_frames(selectable: bool, scoped: bool) -> Result<(), Box<dyn Error>> {
    let mut app = gpui::TestAppContext::single();
    app.update(crate::init_liora);
    let handle = app.add_window(|_, _| PublicPage {
        code: format!(
            "// public geometry selectable={selectable} scoped={scoped}\n{}\n",
            (0..12)
                .map(|i| format!("let value_{i} = {i};"))
                .collect::<Vec<_>>()
                .join("\n")
        )
        .into(),
        selectable,
        scoped,
    });
    let mut window = gpui::VisualTestContext::from_window(handle.into(), &app);
    for mode in [
        liora_core::ThemeMode::Light,
        liora_core::ThemeMode::Dark,
        liora_core::ThemeMode::Light,
    ] {
        window.update(|window, cx| liora_core::apply_theme_mode(window, cx, mode));
        let before = draw_geometry(&mut window)?;
        // Warm only the real cache to avoid waiting on the wall-clock highlight budget
        handle.update(&mut window, |page, _, cx| cache_public_content(page, cx))?;
        let after = draw_geometry(&mut window)?;
        assert_eq!(
            before, after,
            "public CodeBlock changed vertical geometry, mode={mode:?}, selectable={selectable}, scoped={scoped}"
        );
    }
    app.quit();
    Ok(())
}

#[test]
fn public_code_block_preserves_geometry_on_cache_miss_and_theme_change()
-> Result<(), Box<dyn Error>> {
    for (selectable, scoped) in [(false, false), (true, false), (true, true), (false, true)] {
        compare_public_frames(selectable, scoped)?;
    }
    Ok(())
}

#[test]
fn deferred_code_content_preserves_layout_geometry() -> Result<(), Box<dyn Error>> {
    let mut differences = Vec::new();
    let light = liora_theme::Theme::light();
    let fractional = liora_theme::Theme {
        font_size: liora_theme::FontSize {
            md: 14.1,
            ..light.font_size.clone()
        },
        ..light.clone()
    };
    for theme in [light, liora_theme::Theme::dark(), fractional] {
        for (selectable, scoped) in [(false, false), (true, false), (true, true), (false, true)] {
            for (label, code) in content_cases() {
                if let Some(difference) = compare_geometry(&code, selectable, scoped, &theme)? {
                    differences.push(format!(
                        "{label}, theme={}, selectable={selectable}, scoped={scoped}: {difference}",
                        theme.name
                    ));
                }
            }
        }
    }
    if !differences.is_empty() {
        return Err(format!(
            "placeholder -> ready changed GPUI layout geometry\n{}",
            differences.join("\n")
        )
        .into());
    }
    Ok(())
}
