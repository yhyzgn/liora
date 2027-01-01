# Paragraph

`Paragraph` 用于正文段落和混合样式文本流。它接收一个或多个 `Text` 片段，并把这些片段渲染为同一个可选择文本区域；自动换行、inline code、颜色、字重和下划线都不应该把段落拆成多个无法连续选择的块。

段落和同级的 `Text`、`Title` 一样继承父容器的字体和回退列表。片段显式指定的字体优先，行内代码使用代码字体。父容器切换字体时，已有段落会重新排版，不需要手动更换 ID。

## 自动换行连续选择

长段落会根据父容器宽度自动折行。用户从第一行拖到第二行、第三行时，应得到同一个连续选区；点击段落外空白区域会清除当前选区。

双击 `Café` 会选中包括重音符在内的完整单词。三击选中当前逻辑行，自动折行不分割选区，复制时不包含行末换行符。按 `Ctrl+A` 或 `⌘A` 可选中整段。

### 效果

::Demo{component="ParagraphWrapped"}::

### 代码

```rust src="typography/paragraph.rs"
```


## 跨多个文本块选择

当一段内容需要拆成 `Text`、`Title` 与 `Paragraph` 块，但用户仍期望像文档一样从标题拖选到正文时，使用 `SelectableTextGroup`。每个块保留自己的字体、字号、行高和布局，选区与复制跨块共享；`separator` 只决定复制到剪贴板的块间分隔符，不占据屏幕布局。

### 效果

::Demo{component="SelectableTextGroupBasic"}::

### 代码

```rust src="typography/selectable_text_group.rs"
```

## 混合样式片段

多个 `Text` 子片段会被合并成一组 `TextRun`，适合在同一段正文中混排强调、语义色、inline code 和链接式下划线。除非是装饰性文案，否则不建议关闭默认选择能力。

### 效果

::Demo{component="TypographyParagraph"}::

### 代码

```rust src="typography/paragraph.rs"
```
