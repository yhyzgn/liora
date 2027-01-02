# Markdown 文档

`Markdown` 是 Liora 的原生 GPUI 实时编辑与预览控件（兼容旧别名 `MarkdownEditor`），提供类似 **Typora** 与 **Quiet.md** 的所见即所得写作与阅读体验，同时保持纯 Rust 零 WebView、不执行 HTML、不隐式拉取外链资源的安全边界。

## SDK Markdown 能力

`MarkdownDocument` enables tables, strikethrough, task lists, footnotes, definition lists, superscript/subscript, GFM callouts (`NOTE` / `TIP` / `IMPORTANT` / `WARNING` / `CAUTION`), math event parsing and bounded YAML/plus-delimited metadata blocks through the pinned `pulldown-cmark` parser. Headings expose unique document-local IDs and TOC data; `MarkdownView::set_show_toc(true, cx)` enables native Contents buttons. Safe `#fragment` links and numbered footnote/back buttons emit host navigation events; focused references show native previews. HTML remains inert text; image destinations are denied unless the host explicitly approves a local path or decoded `RenderImage` through `set_image_resolver`.

`Markdown` (`MarkdownEditor`) keeps Markdown as its durable source and switches seamlessly between `MarkdownEditMode::Rich` (Typora-style single-canvas instant WYSIWYG editing), `MarkdownEditMode::Split` (side-by-side source + live rendered preview), and `MarkdownEditMode::Source`. Rich mode owns one native editor selection/input handler, smooth exponential-decay gliding caret (`set_smooth_caret`, respecting `reduce_motion`), floating Liquid Glass selection Bubble Menu, Liquid Glass `/` slash command palette, paragraph Focus Mode (`set_focus_mode`), collapsible live heading outline (`set_show_outline`), top reading progress bar, and quiet status bar (`set_show_status_bar`) with CJK/Latin word counts and reading-time estimate.

Inline/display LaTeX math uses bounded `latex-rust` native rasterization at crisp 192 DPI (2x HiDPI) with STIX Two Math and centered display formula cards. Mermaid diagrams use `mermaid-svg` with 20+ supported diagram types (flowchart, sequence, pie, state, class, ER, gantt, mindmap, gitGraph, timeline, quadrant, xychart, radar, C4, etc.) rasterized at 2x HiDPI inside bordered cards with click-to-preview zoom. Fenced code blocks use cached Syntect syntax highlighting with language header bars and one-click copy. The full capability matrix is `docs/markdown-capability-matrix.md`.

## Typora / MarkText 能力对标边界

Native subscript/superscript runs use a smaller size and baseline shift; Linux/Xwayland light/dark captures verify visible scripts beside prose and formulas. The table editor has cell inputs, insert/delete/reorder controls and visual column resizing. Full Typora/MarkText/Quiet.md parity and macOS/Windows native IME remain unclaimed. Existing Linux/Xwayland composition/clipboard evidence predates the unified editor and must not be substituted for its acceptance. Formula and ordinary prose wrapping use bounded native layout heuristics rather than complete Unicode line-breaking parity.

对标范围：CommonMark/GFM 块与行内样式、任务列表、表格工具、脚注跳转、数学/图表呈现、图片权限、前置元数据、目录/内部链接，以及 Source/Rich 编辑的源文档保真。HTML/iframe/video 执行、隐式网络资源和浏览器式 WYSIWYG 不属于 Liora 默认 Markdown 控件边界。

## 块级元素

- Heading
- Paragraph
- BlockQuote
- List / Item
- CodeBlock
- Rule

## 内联元素

- Strong
- Emphasis
- Strikethrough
- Inline code

## 状态机核心

```rust src="markdown/state_machine.rs"
```

## Docs renderer 的当前边界

Docs 私有 renderer 的链接、图片、表格交互由其自身实现决定，不能把 SDK 新增的行为视为 Docs 自动拥有。通用动态文档应使用 MarkdownView 页面介绍的 SDK。
