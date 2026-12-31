use gpui::{
    AppContext, Context, Entity, Focusable, IntoElement, ParentElement, Render, Styled,
    TestAppContext, VisualTestContext, Window,
};
use liora_components::{AppWindowFrame, FormItem, Input, Textarea};
use liora_core::{Locales, LocalesConfig, LocalesMap};
use std::{
    borrow::Cow,
    error::Error,
    sync::{Arc, Mutex},
};

struct RecordingTextSystem {
    inner: gpui::NoopTextSystem,
    lines: Arc<Mutex<Vec<String>>>,
}

impl gpui::PlatformTextSystem for RecordingTextSystem {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> gpui::Result<()> {
        self.inner.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        self.inner.all_font_names()
    }
    fn font_id(&self, descriptor: &gpui::Font) -> gpui::Result<gpui::FontId> {
        self.inner.font_id(descriptor)
    }
    fn font_metrics(&self, id: gpui::FontId) -> gpui::FontMetrics {
        self.inner.font_metrics(id)
    }
    fn typographic_bounds(
        &self,
        font: gpui::FontId,
        glyph: gpui::GlyphId,
    ) -> gpui::Result<gpui::Bounds<f32>> {
        self.inner.typographic_bounds(font, glyph)
    }
    fn advance(&self, font: gpui::FontId, glyph: gpui::GlyphId) -> gpui::Result<gpui::Size<f32>> {
        self.inner.advance(font, glyph)
    }
    fn glyph_for_char(&self, font: gpui::FontId, ch: char) -> Option<gpui::GlyphId> {
        self.inner.glyph_for_char(font, ch)
    }
    fn glyph_raster_bounds(
        &self,
        params: &gpui::RenderGlyphParams,
    ) -> gpui::Result<gpui::Bounds<gpui::DevicePixels>> {
        self.inner.glyph_raster_bounds(params)
    }
    fn rasterize_glyph(
        &self,
        params: &gpui::RenderGlyphParams,
        bounds: gpui::Bounds<gpui::DevicePixels>,
    ) -> gpui::Result<(gpui::Size<gpui::DevicePixels>, Vec<u8>)> {
        self.inner.rasterize_glyph(params, bounds)
    }
    fn layout_line(
        &self,
        text: &str,
        size: gpui::Pixels,
        runs: &[gpui::FontRun],
    ) -> gpui::LineLayout {
        let mut lines = self
            .lines
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        lines.push(text.to_owned());
        self.inner.layout_line(text, size, runs)
    }
    fn recommended_rendering_mode(
        &self,
        font: gpui::FontId,
        size: gpui::Pixels,
    ) -> gpui::TextRenderingMode {
        self.inner.recommended_rendering_mode(font, size)
    }
}

type TestResult = Result<(), Box<dyn Error>>;

const PLACEHOLDER: Locales = Locales::new("audit.retained.placeholder");
const ERROR: Locales = Locales::new("audit.retained.error");
const LABEL: Locales = Locales::new("audit.retained.label");

#[derive(Clone)]
enum Editor {
    Input(Entity<Input>),
    Textarea(Entity<Textarea>),
}

impl Editor {
    fn focus(&self, window: &mut Window, cx: &mut gpui::App) {
        let handle = match self {
            Self::Input(input) => input.focus_handle(cx),
            Self::Textarea(textarea) => textarea.focus_handle(cx),
        };
        window.focus(&handle, cx);
    }

    fn value(&self, cx: &gpui::App) -> String {
        match self {
            Self::Input(input) => input.read(cx).value().to_string(),
            Self::Textarea(textarea) => textarea.read(cx).value(cx).to_string(),
        }
    }

    fn is_focused(&self, window: &Window, cx: &gpui::App) -> bool {
        match self {
            Self::Input(input) => input.focus_handle(cx).is_focused(window),
            Self::Textarea(textarea) => textarea.focus_handle(cx).is_focused(window),
        }
    }
}

struct Surface {
    editor: Editor,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let field = FormItem::new()
            .label(liora_core::tr(cx, LABEL))
            .error(liora_core::tr(cx, ERROR));
        let field = match &self.editor {
            Editor::Input(input) => field.child(input.clone()),
            Editor::Textarea(textarea) => field.child(textarea.clone()),
        };
        AppWindowFrame::new(
            "Retained locale audit",
            gpui::div().flex().flex_col().child(field),
        )
    }
}

fn resources() -> LocalesMap {
    LocalesMap::new()
        .with_locale(
            "en-US",
            [
                (PLACEHOLDER.as_str(), "Enter title"),
                (ERROR.as_str(), "Title is required"),
                (LABEL.as_str(), "Title"),
            ],
        )
        .with_locale(
            "zh-CN",
            [
                (PLACEHOLDER.as_str(), "请输入标题🙂"),
                (ERROR.as_str(), "标题不能为空"),
                (LABEL.as_str(), "标题"),
            ],
        )
}

fn assert_rendered(
    window: &mut VisualTestContext,
    lines: &Mutex<Vec<String>>,
    editor: &Editor,
    placeholder: &str,
    error: &str,
    value: &str,
) -> TestResult {
    window.update(|window, cx| {
        window.draw(cx);
        assert_eq!(editor.value(cx), value);
        assert!(
            editor.is_focused(window, cx),
            "locale switch discarded editor focus"
        );
    });
    let lines = lines
        .lock()
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    println!(
        "layout_lines={lines:?}; expected_placeholder={placeholder:?}; expected_error={error:?}"
    );
    if value.is_empty() {
        assert!(
            lines.iter().any(|line| line == placeholder),
            "placeholder was not laid out: {placeholder}"
        );
    }
    assert!(
        lines.iter().any(|line| line == error),
        "error label was not laid out: {error}"
    );
    Ok(())
}

fn retained_locale_switch(multiline: bool) -> TestResult {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let text_system = Arc::new(RecordingTextSystem {
        inner: gpui::NoopTextSystem,
        lines: lines.clone(),
    });
    // Record both locale passes through the same platform text system.
    let mut app = TestAppContext::builder()
        .with_seed(0)
        .with_text_system(text_system)
        .build();
    app.update(|cx| {
        liora_components::init_liora(cx);
        liora_core::set_locales_config(
            cx,
            LocalesConfig::default()
                .with_resources(resources())
                .with_locale("en-US"),
        );
    });
    let editor = if multiline {
        Editor::Textarea(app.new(|cx| Textarea::new("", cx).rows(3).placeholder(PLACEHOLDER, cx)))
    } else {
        Editor::Input(app.new(|cx| Input::new("", cx).placeholder(PLACEHOLDER)))
    };
    let handle = app.add_window(|_, _| Surface {
        editor: editor.clone(),
    });
    let mut window = VisualTestContext::from_window(handle.into(), &app);
    window.update(|window, cx| editor.focus(window, cx));
    assert_rendered(
        &mut window,
        &lines,
        &editor,
        "Enter title",
        "Title is required",
        "",
    )?;

    window.simulate_input("猫🙂e\u{301}");
    window.simulate_keystrokes("shift-left");
    lines
        .lock()
        .map_err(|error| std::io::Error::other(error.to_string()))?
        .clear();
    window.update(|window, cx| liora_core::apply_locale(window, cx, "zh-CN"))?;
    assert_rendered(
        &mut window,
        &lines,
        &editor,
        "请输入标题🙂",
        "标题不能为空",
        "猫🙂e\u{301}",
    )?;
    window.simulate_input("Z");
    window.update(|window, cx| {
        assert_eq!(editor.value(cx), "猫🙂eZ");
        assert!(
            editor.is_focused(window, cx),
            "locale switch discarded editor focus"
        );
    });

    window.simulate_keystrokes("ctrl-a backspace");
    window.update(|_, cx| assert_eq!(editor.value(cx), ""));
    assert_rendered(
        &mut window,
        &lines,
        &editor,
        "请输入标题🙂",
        "标题不能为空",
        "",
    )?;
    lines
        .lock()
        .map_err(|error| std::io::Error::other(error.to_string()))?
        .clear();
    window.update(|window, cx| liora_core::apply_locale(window, cx, "en-US"))?;
    assert_rendered(
        &mut window,
        &lines,
        &editor,
        "Enter title",
        "Title is required",
        "",
    )?;

    lines
        .lock()
        .map_err(|error| std::io::Error::other(error.to_string()))?
        .clear();
    window.update(|window, cx| {
        let version = liora_core::locales_version(cx);
        liora_core::set_locales_config(
            cx,
            LocalesConfig::default()
                .with_locale("en-US")
                .with_resources(LocalesMap::new().with_locale(
                    "en-US",
                    [
                        (PLACEHOLDER.as_str(), "Updated placeholder"),
                        (ERROR.as_str(), "Updated error 🙂"),
                        (LABEL.as_str(), "Updated label"),
                    ],
                )),
        );
        assert!(liora_core::locales_version(cx) > version);
        window.refresh();
    });
    assert_rendered(
        &mut window,
        &lines,
        &editor,
        "Updated placeholder",
        "Updated error 🙂",
        "",
    )?;
    app.quit();
    Ok(())
}

#[test]
fn retained_input_placeholder_and_error_follow_locale_after_dispatched_edits() -> TestResult {
    retained_locale_switch(false)
}

#[test]
fn retained_textarea_placeholder_and_error_follow_locale_after_dispatched_edits() -> TestResult {
    retained_locale_switch(true)
}
