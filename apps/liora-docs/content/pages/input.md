# Input

`Input` 默认是单行文本输入控件，支持 placeholder、禁用态、清除按钮、密码模式、前后缀和图标。多行场景可显式启用 `.multiline(true)`；需要按可用宽度自动换行时再启用 `.soft_wrap(true)`，光标、指针命中、上下移动和输入法候选定位使用同一份原生排版几何。

原生输入节点复用现有焦点根，提供稳定身份、输入类型、名称、当前值和占位提示；`.id(...)` 可指定根身份。默认名称使用本地化 placeholder，需要独立名称时使用 `.aria_label(...)`。密码节点即使切换为可见文本也不暴露明文值；禁用时保留节点和值但不参与键盘焦点遍历。源码元数据回归不等同于 AT-SPI 或读屏运行验收。

原生输入法的预编辑文本选区会按 UTF-16 映射到 UTF-8 字符边界，支持非 ASCII、emoji 与组合字符。

使用 `.text_align(gpui::TextAlign::Right)` 或 `Center` 可以调整行内对齐。未换行的文字超出可用宽度时，输入框跟随光标或选区的活动端水平滚动。用 Home、End 和 Shift+Home 可检查首尾定位。清除按钮和前后缀始终保留独立空间。

## 基础输入

第二个输入框在按下回车后清空，并保留焦点。`on_enter` 和 `on_submit` 都接收原来的 `&Entity<Input>`、提交文本快照、窗口和 `&mut App`。提交文本不会随回写改变。输入法预编辑期间，输入框不会处理回车提交或插入换行。四个注册方法共用一个处理器，最后一次注册生效。

从旧版迁移时，用提交文本参数或 `input.read(cx).value()` 读取，用 `input.update(cx, |field, cx| field.set_value("", cx))` 修改原实体。下方代码演示构造时注册。已有实体可在 `input.update(...)` 内调用 `field.set_on_enter(handler, cx)`，`handler` 使用相同签名。

### 效果

::Demo{component="InputBasic"}::

### 代码

```rust src="input/basic.rs"
```

## 密码输入

### 效果

::Demo{component="InputPassword"}::

### 代码

```rust src="input/password.rs"
```

## 前后缀

### 效果

::Demo{component="InputAffix"}::

### 代码

```rust src="input/affix.rs"
```

## 可清除与禁用

### 效果

::Demo{component="InputStates"}::

### 代码

```rust src="input/states.rs"
```
