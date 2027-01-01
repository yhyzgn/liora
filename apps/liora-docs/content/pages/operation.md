# Operation

`Operation` 是左侧 Label/说明 + 右侧操作区域的两端对齐布局，适合设置项、控制面板、工具栏行和列表内操作。右侧 action 完全由调用方提供，可以是 `Button`、`Switch`、`Checkbox` 或任意 GPUI 元素。

## 状态颜色

`success()`、`warning()` 和 `danger()` 随当前主题调整文字和底色。在预设之后调用 `status("等待确认")` 可以只改文字。需要自定义颜色时，最后调用 `status_color(...)`，并检查它在明暗背景上的可读性。

## 禁用操作行

使用 `.disabled(true)` 时，行会变暗并从界面中移除交互动作。可用 `.disabled_action_label("docs-operation-delete", "Delete")` 显示静态名称。相同父级下的名称可以重复，ID 必须不同。禁用时动作无法通过点击、键盘或无障碍操作触发。

如果右侧是由宿主持有的 Switch 等实体，在切换禁用状态时继续复用该实体，重新启用后可保留原值。只想禁用右侧控件并保留其完整外观时，可直接使用该控件的禁用 API。

### 效果

::Demo{component="OperationBasic"}::

### 代码

```rust src="operation/basic.rs"
```
