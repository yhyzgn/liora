# Preview

图片预览弹层。Preview 可以包裹缩略图、卡片或按钮等任意原生触发器，打开后使用 Liora Portal 展示居中大图。

## 图片触发

最常见用法是包裹 `Image` 缩略图。缩略图自身关闭 preview，外层 Preview 负责打开大图。内嵌资源可用 `Preview::embedded(bytes)`，与使用同一字节切片的 `Image::embedded(bytes)` 共用已解码图片。远程来源仍可用 `Preview::new(url)`。

在图片上滚动，可围绕指针位置放大至适应窗口时的 8 倍。向相反方向滚动会缩小，回到 1 倍时恢复居中。缩放不会滚动底层页面，每次打开都从 1 倍开始。

### 效果

::Demo{component="PreviewImageTrigger"}::

### 代码

```rust src="preview/image_trigger.rs"
```

## 自定义触发器

Preview 的 child 可以是任意 Liora/GPUI 元素，例如卡片、按钮或自定义行项目。

### 效果

::Demo{component="PreviewCustomTrigger"}::

### 代码

```rust src="preview/custom_trigger.rs"
```

## 关闭策略

打开后焦点移至右上角的关闭按钮。可以点击按钮，或按 Enter、Space 关闭并恢复触发前的焦点。默认也可点击图片外区域或按 Esc 关闭。对于受控流程，可通过 `close_on_escape(false)` 禁用 ESC 关闭，也可以通过 `close_on_click_outside(false)` 禁用点击外部关闭。两项均禁用时，关闭按钮仍可使用。

### 效果

::Demo{component="PreviewEscape"}::

### 代码

```rust src="preview/escape.rs"
```
