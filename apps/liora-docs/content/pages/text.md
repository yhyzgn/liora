# Text

`Text` 是 Liora 的基础文字组件，也是轻量应用文档入口。默认情况下，`Text::new(...)` 可以用鼠标拖拽自由选择文字，并支持 `Ctrl/Cmd + A`、`Ctrl/Cmd + C`。

频繁更新的状态值、卡片标题可用 `Text::label("60 fps")` 和 `Title::label("性能").h4()`。它们保留原生标签和标题语义，跳过内容哈希、选区状态和选择事件。默认标识取自调用位置，同一循环里并列的标签请分别设置稳定的 `.id(...)`。需要复制时可用 `.selectable(true)` 恢复选择。

## 基础文本

`Text` 支持颜色、背景、字号、字重、斜体、下划线、删除线和 inline code 样式。已选中文字会保留在稳定的组件 id 上，不会因为父组件重渲染而丢失。

可选和静态的 `Text`、`Title` 均沿用父级字体与字形回退链。未指定具体字体时使用应用的 UI 配置。标题保留粗体，正文可用 `.font_family(...)` 覆盖字体，代码样式使用代码字体。

父元素通过 `.group("name")` 命名后，文字可用 `.group_hover_primary("name")` 或 `.group_hover_text_color("name", color)` 跟随整组悬停变色；鼠标离开后恢复原色，文字仍支持原生选择和复制。两者同时设置时，主题 primary 的组名和颜色优先。

### 效果

::Demo{component="TextBasic"}::

### 代码

```rust src="typography/text.rs"
```

## 轻量文档

`Text::document(...)`、`TextBlock` 和 `Text::markdown(...)` 用于 About、Help、Release notes、设置说明等原生文档场景。它们复用 Liora 的 `Title`、`Paragraph`、`CodeBlock`、`Card`、`Divider`，不引入 WebView/HTML/DOM runtime。

`.selectable(false)` 会同时关闭文档正文和列表标记（项目符号、序号）的选择与选择焦点。

### 效果

::Demo{component="TextDocumentBlocks"}::

### 代码

```rust src="typography/document_blocks.rs"
```

## Markdown 子集

`Text::markdown(...)` 适合应用内 help/about，不支持完整 CommonMark，但覆盖标题、段落、引用、列表、分隔线和 fenced code。

### 效果

::Demo{component="TextMarkdown"}::

### 代码

```rust src="typography/markdown.rs"
```
