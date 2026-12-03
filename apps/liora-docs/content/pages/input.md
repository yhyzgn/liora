# Input

`Input` 默认是单行文本输入控件，支持 placeholder、禁用态、清除按钮、密码模式、前后缀和图标。多行场景可显式启用 `.multiline(true)`；需要按可用宽度自动换行时再启用 `.soft_wrap(true)`，光标、指针命中、上下移动和输入法候选定位使用同一份原生排版几何。默认输入路径不变。

原生输入节点复用现有焦点根，提供稳定身份、输入类型、名称、当前值和占位提示；`.id(...)` 可指定根身份。默认名称使用本地化 placeholder，需要独立名称时使用 `.aria_label(...)`。密码节点即使切换为可见文本也不暴露明文值；禁用时保留节点和值但不参与键盘焦点遍历。源码元数据回归不等同于 AT-SPI 或读屏运行验收。

原生输入法的预编辑文本选区会按 UTF-16 映射到 UTF-8 字符边界，支持非 ASCII、emoji 与组合字符。

## 基础输入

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
