# ColorPicker

`ColorPicker` 用于选择颜色值，支持取色弹层、预设色、透明度和禁用状态。

## 基础用法

默认展示颜色方块和当前颜色文本，点击后打开原生取色弹层。使用 Tab 聚焦触发器时会显示焦点边框，Enter 或空格打开弹层，Esc 关闭。

RGB 值变化时，`on_change` 在新值写入后同步调用，可读取或更新同一选择器实体。调整色相或透明度本身不会触发 RGB 变更回调。

### 效果

::Demo{component="ColorPickerBasic"}::

### 代码

```rust src="color_picker/basic.rs"
```

## 自定义预设色

通过 `presets` 替换底部快捷色板。按下预设色后，在同一色块上释放才会选中并关闭弹层。拖出后释放会取消选择，也不会更改经过的取色区域。

### 效果

::Demo{component="ColorPickerPresets"}::

### 代码

```rust src="color_picker/presets.rs"
```

## 隐藏文本标签

`show_label(false)` 仅展示颜色方块触发器，并可禁用点击外部/ESC 自动关闭以保留取色上下文。

### 效果

::Demo{component="ColorPickerCompact"}::

### 代码

```rust src="color_picker/compact.rs"
```

## 禁用状态

禁用后不可打开弹层。

### 效果

::Demo{component="ColorPickerDisabled"}::

### 代码

```rust src="color_picker/disabled.rs"
```
