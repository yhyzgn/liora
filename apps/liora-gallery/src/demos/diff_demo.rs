use gpui::{AnyView, App, Context, Entity, IntoElement, Render, Subscription, Window, prelude::*};
use liora_components::layout_helpers::{page, section};
use liora_components::{DiffDocument, DiffEvent, DiffLayout, DiffView, Space, Text};

const BEFORE_SOURCE: &str = r#"use liora_theme::Theme;

pub struct SurfaceStyle {
    pub background: u32,
    pub radius: f32,
    pub shadow_enabled: bool,
}

pub fn build_popover_style(dark: bool) -> SurfaceStyle {
    if dark {
        SurfaceStyle {
            background: 0x18181c,
            radius: 6.0,
            shadow_enabled: false,
        }
    } else {
        SurfaceStyle {
            background: 0xffffff,
            radius: 6.0,
            shadow_enabled: true,
        }
    }
}

pub fn format_title(name: &str) -> String {
    format!("Liora - {name}")
}
"#;

const AFTER_SOURCE: &str = r#"use liora_theme::{GlassSurfaceKind, Theme};

pub struct SurfaceStyle {
    pub background: u32,
    pub radius: f32,
    pub specular_highlight: bool,
    pub shadow_enabled: bool,
}

pub fn build_popover_style(theme: &Theme) -> SurfaceStyle {
    let glass = theme.glass_surface(GlassSurfaceKind::Popover);
    if theme.is_dark() {
        SurfaceStyle {
            background: 0x22242c,
            radius: glass.radius,
            specular_highlight: true,
            shadow_enabled: true,
        }
    } else {
        SurfaceStyle {
            background: 0xffffff,
            radius: glass.radius,
            specular_highlight: true,
            shadow_enabled: true,
        }
    }
}

pub fn format_title(name: &str) -> String {
    format!("Liora · {name}")
}
"#;

pub fn render(cx: &mut App) -> AnyView {
    cx.new(DiffDemo::new).into()
}

struct DiffDemo {
    view: Entity<DiffView>,
    status: String,
    _subscription: Subscription,
}

impl DiffDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let view = cx.new(|cx| {
            let mut diff = DiffView::new(
                DiffDocument::new(BEFORE_SOURCE, AFTER_SOURCE).paths(
                    Some("crates/liora-theme/src/surface.rs".into()),
                    Some("crates/liora-theme/src/surface.rs".into()),
                ),
                cx,
            )
            .expect("demo input is within diff limits")
            .on_locate(|location, _, cx| {
                cx.write_clipboard(
                    gpui::ClipboardKind::Standard,
                    gpui::ClipboardItem::new_string(format!(
                        "before={:?}, after={:?}",
                        location.before_line, location.after_line
                    )),
                );
            });
            diff.set_layout(DiffLayout::SideBySide, cx);
            diff
        });
        let subscription = cx.subscribe(&view, |this: &mut Self, _, event: &DiffEvent, cx| {
            this.status = format!("宿主收到审阅事件：{event:?}（原始源码不会被直接改写）。");
            cx.notify();
        });
        Self {
            view,
            status: "支持 Unified / Split 双视图切换、字符级行内高亮、可折叠 hunk、增删统计条与逐块 Accept/Reject 审阅。".into(),
            _subscription: subscription,
        }
    }
}

impl Render for DiffDemo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        page(
            "DiffView 差异审阅",
            "原生 UTF-8 代码差异审阅控件，支持统一/双栏对齐视图、行内字符级高亮、可折叠 hunk、5 格 diffstat 统计条与逐块审阅事件。",
            Space::new().vertical().gap_lg().child(section(
                "多 Hunk 代码审阅（默认 Split 双栏，可随时切换 Unified）",
                "支持双栏对齐、字符级行内高亮、可折叠 hunk、5 格 diffstat 与逐块 Accept/Reject 审阅。",
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(Text::new(self.status.clone()).sm())
                    .child(self.view.clone()),
            )),
        )
    }
}
