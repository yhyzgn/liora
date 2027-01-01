# TimePicker

`TimePicker` 用于选择时分秒，支持自定义展示格式、固定步进、隐藏秒和禁用状态。

## 基础用法

选择时分秒；Gallery 和本页共用同一个示例，通过 `on_change` 保存已提交的时间并通知反馈视图更新“当前选择”。键盘移动只预览，不会提前触发回调。鼠标在同一触发器内按下并释放可开合面板，在同一选项内按下并释放可提交。拖出原热区后释放会取消这次操作。

面板默认向下展开。窗口底边空间不足且上方空间更多时，面板会向上展开。

### 键盘操作

- `Tab` 聚焦启用的触发器，`Enter` / `Space` 打开面板并聚焦时间列组合。
- `Left` / `Right` 切换小时、分钟、秒列；隐藏秒时跳过秒列。
- `Up` / `Down` 按当前列的可选值循环预览，遵循 `minute_step` / `second_step`；`Home` / `End` 预览当前列的首项 / 末项。
- `Enter` / `Space` 提交一次并关闭面板，焦点返回触发器。
- `Escape` 放弃预览并关闭面板，焦点返回触发器；`close_on_escape(false)` 可禁用此关闭方式。
- `Tab` / `Shift+Tab` 放弃预览、关闭面板，并移至触发器之后 / 之前的控件，不提交也不困住焦点。

### 效果

::Demo{component="TimePickerBasic"}::

### 代码

```rust src="time_picker/basic.rs"
```

## 自定义展示格式

使用 `format` 设置输入框中的时间展示格式；此例保留 `close_on_click_outside(false)` / `close_on_escape(false)`，点击外部或按 Escape 不关闭面板。仍可用 Enter / Space 确认或 Tab / Shift+Tab 放弃预览离开。

### 效果

::Demo{component="TimePickerFormatted"}::

### 代码

```rust src="time_picker/formatted.rs"
```

## 固定步进

通过 `minute_step` 和 `second_step` 控制列表中的可选值间隔，键盘 Up / Down 也在这些可选值间循环。

### 效果

::Demo{component="TimePickerStepped"}::

### 代码

```rust src="time_picker/stepped.rs"
```

## 隐藏秒

`without_seconds` 仅展示小时和分钟，键盘 Left / Right 不会进入隐藏的秒列。

### 效果

::Demo{component="TimePickerNoSeconds"}::

### 代码

```rust src="time_picker/no_seconds.rs"
```

## 禁用状态

禁用后不可打开时间面板，也不参与 Tab 焦点遍历。

### 效果

::Demo{component="TimePickerDisabled"}::

### 代码

```rust src="time_picker/disabled.rs"
```
