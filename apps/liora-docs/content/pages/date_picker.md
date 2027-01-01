# DatePicker

`DatePicker` 用于选择日期、日期范围、月份/月范围和年份/年范围，支持自定义展示格式与禁用状态。
保留 `DatePicker` 实体以跨渲染保存弹层与键盘状态；使用 `value` / `range`、`format`、`disabled`、`close_on_escape` 和 `close_on_click_outside` 配置它，并通过 `on_change`、`on_range_change` 或 `on_selection_change` 接收已提交的值。范围选择先提交起点，再提交终点；回调接收同一次提交的快照。

## 基础用法

选择单个日期，并可从组件状态读取当前值。

未设置初始值时，面板默认显示创建组件时的本地当前月份，选中值仍为空；显式调用 `value` 或 `range` 会改为显示所选日期或区间起点的月份。组件创建后不会随跨月自动切换面板月份。

### 效果

::Demo{component="DatePickerBasic"}::

### 代码

```rust src="date_picker/basic.rs"
```

## 键盘与焦点

用鼠标打开面板时，日期、月份或年份网格保留选中底色。按方向键后，活动项会显示键盘焦点框。

六种日期、月份、年份及其范围模式均支持键盘操作。

- 启用状态下，触发器可通过 Tab 聚焦；按 Enter 或 Space 打开面板并聚焦活动单元格。活动项与已选值分开，移动不会提前提交。当前视图有已选值时从该值开始，否则从视图首项开始。
- 日期及日期范围模式中，← / → 移动一天，↑ / ↓ 移动七天，Home / End 移到当前周首尾。Page Up / Page Down 直接翻月。目标月份较短时，活动项落在该月最后一天。月份模式按三列排列，方向键按一个月或三个月移动；年份模式按四列排列，方向键按一年或四年移动。月份和年份模式的 Home / End 移到所在行首尾。
- 导航按钮按视觉顺序后接网格：日期及日期范围有四个按钮，月份和年份及其范围有两个。网格按 Shift+Tab 返回末个按钮，按 Tab 则关闭面板并继续到触发器之后的焦点项；首个按钮按 Shift+Tab 关闭面板并继续到触发器之前的焦点项，不会循环困住焦点。年份导航每次移动 12 年。
- 在活动项上按 Enter 或 Space 提交。单值模式关闭并归还触发器焦点；范围模式首次提交保留起点并继续选择终点，第二次提交按先后顺序保存区间、关闭并归还焦点。
- Escape 遵循 `close_on_escape`：允许关闭时取消尚未提交的移动并归还焦点。点击外部关闭不会主动抢回焦点。带修饰键的按键交由宿主处理，Tab / Shift+Tab 保持上述遍历规则。
- 使用 `set_disabled` 动态禁用会关闭面板并释放其焦点，不提交活动项。`set_value` / `set_range` 会重新定位活动项，但不会发出用户选择回调。用户选择回调允许读取或更新同一组件；专用值回调先于 `on_selection_change`，两者收到同一次选择的快照。

相邻月份日期可通过鼠标选择。日期使用包含公元 0 年及负年份的公历规则。上述行为尚未完成原生辅助技术验证，不代表原生屏幕阅读器支持认证。

## 自定义展示格式

通过 `format` 将日期展示为业务需要的字符串格式；同时可以配置 `close_on_click_outside(false)` / `close_on_escape(false)` 控制弹层关闭策略。

### 效果

::Demo{component="DatePickerFormatted"}::

### 代码

```rust src="date_picker/formatted.rs"
```

## 日期范围

调用 `date_range()` 后可以选择开始日期和结束日期。示例从 12 月跨到 1 月。业务代码可以在 `on_range_change` 中只处理两个端点都存在的通知，每次选完一个区间只收到一次完整通知。

### 效果

::Demo{component="DatePickerRange"}::

### 代码

```rust src="date_picker/range.rs"
```

## 月份选择

调用 `month()` 按月粒度选择。

### 效果

::Demo{component="DatePickerMonth"}::

### 代码

```rust src="date_picker/month.rs"
```

## 月份范围

调用 `month_range()` 选择月份区间。

### 效果

::Demo{component="DatePickerMonthRange"}::

### 代码

```rust src="date_picker/month_range.rs"
```

## 年份选择

调用 `year()` 按年粒度选择。

### 效果

::Demo{component="DatePickerYear"}::

### 代码

```rust src="date_picker/year.rs"
```

## 年份范围

调用 `year_range()` 选择年份区间，并可配合年份格式化。

### 效果

::Demo{component="DatePickerYearRange"}::

### 代码

```rust src="date_picker/year_range.rs"
```

## 禁用状态

禁用后不可打开选择面板。

### 效果

::Demo{component="DatePickerDisabled"}::

### 代码

```rust src="date_picker/disabled.rs"
```
