# Label

`Label` 是 Icon + Text 的轻量组合控件，用于指标名、状态说明、列表前缀和操作行标题。它支持内置 Lucide 图标、自定义图标元素、图标与文字间距、颜色和字号配置。

## 关联输入框

点击「项目名称」会把焦点交给输入框，可直接打字。按下后拖出标签再释放会取消操作。Tab 只停在可用控件上。每个目标在同一层级使用一个关联标签。

用 `for_control(&field, cx)` 关联已有实体。宿主在输入框上设置 `aria_label`，并把同一个禁用状态传给标签和输入框。`required(true)` 显示星号，表单负责校验。

### 效果

::Demo{component="LabelBasic"}::

### 代码

```rust src="label/basic.rs"
```
