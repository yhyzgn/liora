use gpui::{App, Context, Entity, IntoElement, Render, Window, prelude::*};
use liora_components::layout_helpers::{page, section, showcase_card_wide};
use liora_components::{Flex, Markdown, MarkdownImage};

const SOURCE: &str = r#"# Liora Markdown — 原生实时编辑与预览

点击任意段落即可像 **Typora** / **Quiet.md** 一样直接编辑，所见即所得实时更新。

支持丰富的行内排版：**加粗 Bold**、*斜体 Italic*、~~删除线 Strike~~、`inline_code()`、==高亮标记 Highlight==、上标 E = mc^2^、下标 H~2~O~1~、安全链接 [Liora GitHub](https://github.com/yhyzgn/liora) 以及脚注引用[^1]。

> [!NOTE]
> 这是 **Note 说明** 提示块，支持直接点击编辑正文并保持语义左侧强调条与柔和底色。

> [!TIP]
> 选中任意文本会弹出 **Liquid Glass 浮动格式气泡栏**；在空行输入 `/` 可唤出中英双语斜杠命令面板。

> [!IMPORTANT]
> 底部状态栏可一键切换 **所见即所得 (Rich)**、**分栏预览 (Split)** 与 **源码 (Source)**，同一撤销栈无缝同步。

> [!WARNING]
> 启用底部「聚焦」按钮可进入 Typora 段落聚焦模式，非当前段落柔和淡化。

> [!CAUTION]
> HTML 脚本与未授权外链图片默认安全隔离，绝不引入 WebView 或 DOM 执行风险。

## 引用、列表与交互式任务清单

> 这是一段经典引用块（BlockQuote），支持直接编辑而无需手动维护 `>` 前缀。
>
> > 支持嵌套引用结构，层次清晰。

- 无序列表项：原生 GPUI 排版与悬挂缩进
  - 二级嵌套列表项：支持中英文混排
- 点击下方复选框即可实时切换源码中的 `[x]` / `[ ]`

1. 第一条有序列表项
2. 第二条有序列表项
3. 第三条有序列表项

- [x] 平滑指数衰减光标（CaretGlide）与浮动格式气泡栏
- [x] 20+ 种 Mermaid 2x HiDPI 图表与点击放大预览
- [ ] 点击此任务项体验实时勾选回写 Markdown 源码

---

## 原生可编辑表格（多对齐方式）

| 能力模块 | 渲染引擎 | 状态 |
| :--- | :---: | ---: |
| 文本排版与选区 | Native GPUI | 已完成 |
| 数学公式 LaTeX | STIX Two Math (192 DPI) | 已完成 |
| 图表 Mermaid | mermaid-svg + 2x HiDPI | 已完成 |
| 语法高亮代码块 | Syntect 缓存高亮 | 已完成 |

## 语法高亮代码块

```rust
use liora_components::{Markdown, MarkdownEditMode};

pub fn build_editor(source: &str, cx: &mut gpui::Context<Markdown>) -> Markdown {
    let mut md = Markdown::new(source, cx);
    md.set_show_outline(true, cx);
    md.set_focus_mode(false, cx);
    md
}
```

```typescript
interface EditorStats {
  words: number;
  readingMinutes: number;
  mode: "rich" | "split" | "source";
}
```

## LaTeX 数学公式（行内 + 块级高清渲染）

行内公式示例：质能方程 $E = mc^2$，高斯积分 $\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}$，欧拉恒等式 $e^{i\pi} + 1 = 0$。

```math
\sum_{i=1}^{n} i^2 = \frac{n(n+1)(2n+1)}{6}
```

```math
x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
```

## Mermaid 多类型图表（点击卡片可放大预览）

### 流程图（Flowchart）

```mermaid
flowchart LR
    A[Markdown 源码] --> B[增量 AST 解析]
    B --> C{编辑模式}
    C -->|Rich| D[Typora 所见即所得]
    C -->|Split| E[双栏实时预览]
    C -->|Source| F[纯源码编辑]
```

### 时序图（Sequence Diagram）

```mermaid
sequenceDiagram
    participant U as 用户
    participant E as Markdown 引擎
    participant G as GPUI 渲染器
    U->>E: 输入 **加粗** 或 / 命令
    E->>G: 增量更新受影响块
    G-->>U: 120fps 平滑光标与即时预览
```

### 饼图（Pie Chart）

```mermaid
pie title Liora Markdown 渲染耗时占比
    "文本排版" : 42
    "代码块高亮" : 23
    "数学与图表缓存" : 20
    "布局与光标" : 15
```

### 状态机图（State Diagram）

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Editing : 点击或输入
    Editing --> BubbleMenu : 选中文本
    Editing --> SlashPalette : 输入 /
    BubbleMenu --> Editing : 应用格式
    SlashPalette --> Editing : 插入块级元素
```

## 宿主授权图片与脚注

![Local Gallery image](gallery-image)

[^1]: 这是文档脚注内容，悬停引用可预览，点击可双向平滑跳转。
"#;

pub struct MarkdownDemo {
    document: Entity<Markdown>,
    fill_height: bool,
}

pub fn render(cx: &mut App) -> Entity<MarkdownDemo> {
    new_with_height(cx, false)
}

pub fn render_filling(cx: &mut App) -> gpui::AnyView {
    new_with_height(cx, true).into()
}

fn new_with_height(cx: &mut App, fill_height: bool) -> Entity<MarkdownDemo> {
    cx.new(|cx| {
        let document = cx.new(|cx| {
            let mut editor = Markdown::new(SOURCE, cx);
            editor.set_show_outline(true, cx);
            editor.set_image_resolver(
                |destination| {
                    (destination == "gallery-image").then(|| {
                        MarkdownImage::File(
                            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                                .join("assets/local.jpeg"),
                        )
                    })
                },
                cx,
            );
            editor
        });
        MarkdownDemo {
            document,
            fill_height,
        }
    })
}

impl MarkdownDemo {
    #[cfg(debug_assertions)]
    pub fn document(&self) -> Entity<Markdown> {
        self.document.clone()
    }
}

impl Render for MarkdownDemo {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if self.fill_height {
            return Flex::new()
                .id("markdown-demo-scroll")
                .column()
                .size_full()
                .min_h_0()
                .child(self.document.clone())
                .into_any_element();
        }
        page(
            "Markdown 文档",
            "纯 Rust 原生 GPUI 所见即所得 Markdown 编辑器：支持 Typora 即时预览、分栏预览、平滑光标、浮动格式气泡栏、/ 斜杠面板、5 类 Callout、LaTeX 公式、多类型 Mermaid 图表与高亮代码块。",
            section(
                "全元素实时编辑与即时预览",
                "直接点击任意段落、标题、表格、任务项编辑；选中文本弹出 Liquid Glass 格式气泡栏；空行输入 / 唤出斜杠菜单；底部状态栏切换所见即所得 / 分栏预览 / 源码 / 大纲 / 聚焦。",
                showcase_card_wide(
                    "Markdown 综合演练场",
                    "包含 H1–H3、全行内样式、5 类 Callout、嵌套引用与列表、可勾选任务、对齐表格、Rust/TS 高亮代码、LaTeX 公式、Flowchart/Sequence/Pie/State Mermaid 图表、脚注与图片。",
                    Flex::new()
                        .id("markdown-demo-scroll")
                        .column()
                        .w_full()
                        .height_units(560.0)
                        .child(self.document.clone()),
                ),
            ),
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        EntityInputHandler, PlatformInput, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase,
        point, px, size,
    };
    use liora_components::MarkdownEditMode;

    #[test]
    fn shared_demo_has_a_bounded_scrollable_document() {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.update(render);
        let scroll = app.update(|cx| {
            let document = demo.read(cx).document.clone();
            document.update(cx, |editor, cx| {
                let source = format!("{}{}", editor.source(), "\n\nMore content.\n".repeat(60));
                editor.set_source(source, cx);
            });
            document.read(cx).scroll_handle()
        });
        let handle = app.open_window(size(px(1200.), px(900.)), |_, _| DemoView(demo));
        app.update_window(handle.into(), |_, window, cx| {
            window.draw(cx);
            let before = scroll.logical_scroll_top();
            let bounds = scroll.viewport_bounds();
            assert!(bounds.size.height > px(0.) && bounds.size.height <= px(560.));
            window.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position: bounds.center(),
                    delta: ScrollDelta::Pixels(point(px(0.), px(-120.))),
                    touch_phase: TouchPhase::Moved,
                    ..Default::default()
                }),
                cx,
            );
            window.draw(cx);
            let after = scroll.logical_scroll_top();
            assert!(
                after.item_ix > before.item_ix || after.offset_in_item > before.offset_in_item,
                "wheel input must scroll virtual Markdown rows"
            );
        })
        .unwrap();
        app.quit();
    }

    #[test]
    fn shared_demo_types_markdown_syntax_in_the_native_surface() {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.update(render);
        let document = app.update(|cx| demo.read(cx).document.clone());
        let handle = app.open_window(size(px(1200.), px(900.)), |_, _| DemoView(demo));
        app.update_window(handle.into(), |_, window, cx| {
            document.update(cx, |editor, cx| {
                editor.focus_source_offset(SOURCE.len(), window, cx);
            });
            window.draw(cx);
            document.update(cx, |editor, cx| {
                editor.begin_undo_group();
                for character in "**typed**".chars() {
                    EntityInputHandler::replace_text_in_range(
                        editor,
                        None,
                        &character.to_string(),
                        window,
                        cx,
                    );
                }
                editor.end_undo_group();
            });
            window.draw(cx);
            let source = document.read(cx).source();
            assert!(source.ends_with("\n**typed**"));
            assert!(source.contains("**加粗 Bold**"));
            assert!(source.contains("```mermaid\nflowchart LR"));
            assert!(source.contains("```mermaid\npie title"));
            assert!(source.contains("```mermaid\nstateDiagram-v2"));
            assert!(source.contains("![Local Gallery image](gallery-image)"));
            document.update(cx, |editor, cx| {
                assert!(editor.undo(cx));
                assert_eq!(editor.source(), SOURCE);
                assert!(editor.redo(cx));
                assert!(editor.source().ends_with("\n**typed**"));
            });
        })
        .unwrap();
        app.quit();
    }

    #[test]
    fn shared_demo_supports_split_preview_focus_mode_and_outline() {
        let mut app = TestAppContext::single();
        app.update(liora_components::init_liora);
        let demo = app.update(render);
        let document = app.update(|cx| demo.read(cx).document.clone());
        let handle = app.open_window(size(px(1200.), px(900.)), |_, _| DemoView(demo));
        app.update_window(handle.into(), |_, window, cx| {
            document.update(cx, |editor, cx| {
                assert_eq!(editor.mode(), MarkdownEditMode::Rich);
                assert!(editor.show_status_bar());
                assert!(editor.smooth_caret());
                assert!(editor.show_outline());
                editor.set_focus_mode(true, cx);
            });
            window.draw(cx);
            document.update(cx, |editor, cx| {
                assert!(editor.focus_mode());
                editor.set_mode(MarkdownEditMode::Split, cx);
            });
            window.draw(cx);
            document.update(cx, |editor, cx| {
                assert_eq!(editor.mode(), MarkdownEditMode::Split);
                editor.set_mode(MarkdownEditMode::Source, cx);
            });
            window.draw(cx);
            document.update(cx, |editor, cx| {
                assert_eq!(editor.mode(), MarkdownEditMode::Source);
                editor.set_mode(MarkdownEditMode::Rich, cx);
            });
            window.draw(cx);
            assert_eq!(document.read(cx).mode(), MarkdownEditMode::Rich);
        })
        .unwrap();
        app.quit();
    }

    struct DemoView(Entity<MarkdownDemo>);
    impl Render for DemoView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.clone()
        }
    }
}
