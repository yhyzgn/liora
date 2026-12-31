# Typography

Liora Typography 可以把多个不同样式的文本片段合成为同一个 `StyledText` 流。

这意味着 **strong**、*emphasis*、~~strike~~ 和 `inline code` 可以在同一段落内自动折行，而不是拆成多个独立块。

`Text`、`Title`、`Paragraph` 以及 `Text::document(...)` 里的标题、段落、引用和列表文字默认都可以用鼠标拖拽自由选择，并支持 `Ctrl/Cmd + A`、`Ctrl/Cmd + C`。只有装饰性标签、状态短文案等不希望被选中的场景，才需要显式调用 `.selectable(false)`。

普通 `Text` 和 `Paragraph` 将当前可见文字作为原生 Label 的 value 暴露；`Title` 暴露带显式名称和 1–6 层级的 Heading。`.selectable(false)` 仅关闭选择，不隐藏无障碍文字；不会新增 Tab 停靠点或重复的字形文字节点。下方与 Gallery 共用的多语言 Paragraph 同时展示此语义。此契约不等于屏幕阅读器语音或 AT 文本范围选择验收。

文档列表的每个标记都使用对应文档叶子的稳定身份，重复的项目符号和重新从 1 开始的有序列表不会共享选择实体；`.selectable(false)` 仍关闭标记选择。GPUI 指针回归覆盖焦点保留与复制，不代表启用原生 AT 后的验收。

Linux 的 AT-SPI 属性取决于 AccessKit 适配器。SDK 的 Heading 节点保留层级，但当前 `accesskit_atspi_common 0.21.2` 不会将其映射为 `GetAttributes()["level"]`。

Linux 上若缺少 GPUI 的默认字体 IBM Plex Sans，系统默认路径可能丢失请求的字重。使用中文可变字体时，建议显式选择已安装的主字体，并验证实际字形。

## Title 标题层级

与 Gallery 共用以下 h1–h6 标题，每个标题保留独立名称和层级；默认仍支持鼠标选择与复制。

### 效果

::Demo{component="TypographyTitles"}::

### 代码

```rust src="typography/titles.rs"
```

## Text

`Text` 用于描述一段文字及其样式：颜色、背景、字号、字重、斜体、下划线、删除线和等宽字体。它默认启用原生鼠标选择；如果只是按钮内装饰性文案或状态标签，可以调用 `.selectable(false)` 关闭。默认情况下，普通文本使用 GPUI 的系统 UI 字体；`code_style` 只表达 inline code 语义，不会强制品牌字体。应用如需固定字体，应通过 `FontConfig::system().with_ui_families([...]).with_ui_weight(...).with_code_families([...])` 指定有序 family 兜底列表和可选默认字重，或先用 `load_app_fonts` / `load_fonts_from_dir` / `load_font_assets` / `load_embedded_fonts` 注册私有字体资源后再配置 fallback 列表。建议原生应用优先发布 TTF/OTF/TTC/OTC，并通过 `FontLoadOptions::require_family` 验证目标 family 确实被当前 GPUI 后端识别。

### 效果

::Demo{component="TextBasic"}::

### 代码

```rust src="typography/text.rs"
```

## 多语言字形与平台回退

Gallery Typography 和下方示例共用同一原生 Paragraph，包含 Latin、CJK、emoji 与组合附加符。family 可用或 glyph ID 非零都不代表能显示：固定 Linux/WGPU 后端下，Noto Color Emoji 的 COLRv1 字体可能产生空 raster。宿主需选择后端兼容的字体；官方 Noto Color Emoji v2.051 CBDT/CBLC 字体已通过隔离原生样例验证。SDK 不下载字体、不修改系统 fontconfig。此样例不是完整 Unicode 或系统 IME 验收；`multilingual_font_native_smoke` 同时检查实际字形和非空栅格像素。

### 效果

::Demo{component="TypographyMultilingual"}::

### 代码

```rust src="typography/multilingual.rs"
```

## Paragraph

`Paragraph` 接收一个或多个 `Text` 片段，并把它们拼接为单个 GPUI `StyledText`。默认情况下整段文字作为连续文本流可被鼠标拖拽选择，即使不同片段使用了不同颜色、字重或 inline code 样式。

### 效果

::Demo{component="TypographyParagraph"}::

### 代码

```rust src="typography/paragraph.rs"
```

## 自举意义

文档渲染不实现独立排版引擎，而是依赖 Liora 自己的 Typography 组件。这样文档能力和组件库能力会同步成长。


## Text 结构化文档块

`Text::document(...)` 覆盖原先 TextView 的结构化文档能力，用同一个 Text 入口渲染 About、Help、Release notes、设置说明等轻量原生文档。它复用 Liora 的 `Title`、`Paragraph`、`CodeBlock`、`Card`、`Divider`，不引入 WebView/HTML/DOM runtime。

### 效果

::Demo{component="TextDocumentBlocks"}::

### 代码

```rust src="typography/document_blocks.rs"
```

## Text Markdown 子集

`Text::markdown(...)` 适合应用内 help/about，不支持完整 CommonMark，但能覆盖标题、段落、引用、列表、分隔线和 fenced code。

### 效果

::Demo{component="TextMarkdown"}::

### 代码

```rust src="typography/markdown.rs"
```

## Text 无边框嵌入

需要把说明嵌入设置页、侧栏详情或空状态时，可以关闭外框并控制 selectable。下面示例使用 `.selectable(false)` 演示装饰性说明的 opt-out；常规正文不要关闭选择能力。

### 效果

::Demo{component="TextDocumentInline"}::

### 代码

```rust src="typography/document_inline.rs"
```
