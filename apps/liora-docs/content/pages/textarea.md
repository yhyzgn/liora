# Textarea

输入法预编辑期间，Return 由输入法处理。结束预编辑后再次按 Return 才会换行，且仍受最大长度限制。

`Textarea` 用于多行文本输入，支持自动换行、最小可见行数、最大长度限制和字数提示

长行按可用内容宽度换行，不向编辑值插入换行符；`Home` / `End` 定位到原文逻辑行的首尾，配合 `Shift` 只扩展到该逻辑行边界，并保留相邻行及 CRLF 换行序列

`.rows(n)` 设置最小可见行数，不是固定高度或内置滚动容器；超长文档需要宿主提供可滚动布局

通过公开 `Focusable::focus_handle(cx)` 可将焦点交给保留的内部编辑器；在保存回调中使用 `textarea.read(cx).value(cx)` 读取当前编辑文本，由宿主负责持久化。

## 基础多行

Gallery 与 Docs 共用下方示例：`Focus textarea` 通过公开焦点接口聚焦编辑器，`Read value` 读取当前文本并在下方原样显示宿主持有的内存快照。继续输入不会改变上次快照，再次读取才会更新；示例不写磁盘，也不会自动保存。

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
