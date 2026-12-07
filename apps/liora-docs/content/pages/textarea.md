# Textarea

`Textarea` 用于多行文本输入，支持行数、最大长度限制和字数提示。

通过公开 `Focusable::focus_handle(cx)` 可将焦点交给保留的内部编辑器；在保存回调中使用 `textarea.read(cx).value(cx)` 读取当前编辑文本，由宿主负责持久化。

## 基础多行

### 效果

::Demo{component="TextareaBasic"}::

### 代码

```rust src="textarea/basic.rs"
```

## 长度限制

`.max_length(n)` 复用内部 `Input` 的编辑限制：按 Unicode 标量值计数，而非 UTF-8 字节、UTF-16 单元或字素簇（例如 `e` 加组合重音计为 2）。键入、粘贴或输入法预编辑后的完整文本若超过上限，会拒绝整次编辑，不截断文本，并保留原有选区和预编辑状态。初始值保持不变，即使已超过上限；`0` 表示不接受非空编辑，未设置时不限制长度。

### 效果

::Demo{component="TextareaLimit"}::

### 代码

```rust src="textarea/limit.rs"
```
