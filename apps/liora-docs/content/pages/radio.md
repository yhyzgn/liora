# Radio

`Radio` 用于单选项和单选组，适合互斥选择场景。

启用的独立 Radio 可按 Tab 获得焦点，再按 Enter 或 Space 选中；RadioGroup 按 Tab 时只进入整组一次，再用方向键切换相邻选项。鼠标左键必须在同一选项上按下并松开才会改变选择。禁用项不进入 Tab 顺序，也不会改变选择。初始选择索引超出范围时选择最后一个选项；空组没有选中项，方向键不会改变选择。

鼠标按下后拖出再松开，未选中的单选项保留普通边框。用键盘聚焦时，独立选项的圆点外显示焦点环，单选组沿整组边缘显示轮廓。

## 基础状态

### 效果

::Demo{component="RadioBasic"}::

### 代码

```rust src="radio/basic.rs"
```

## 单选组

### 效果

::Demo{component="RadioGroup"}::

### 代码

```rust src="radio/group.rs"
```

## 按钮样式

### 效果

::Demo{component="RadioButtons"}::

### 代码

```rust src="radio/buttons.rs"
```


## 自定义选项样式与布局

### 效果

::Demo{component="RadioCustom"}::

### 代码

`option_style` 负责容器、颜色、间距和选中态样式；`option_renderer` 可以按 `selected` / `index` 渲染完全自定义的选项内容，例如图标、说明文本和选中态徽标。

```rust src="radio/custom.rs"
```
