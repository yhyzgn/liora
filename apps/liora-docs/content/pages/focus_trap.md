# FocusTrap

`FocusTrap` 仅保存焦点策略数据：是否启用 trap、关闭时是否恢复焦点、是否允许 Escape 关闭。创建或修改此值不会自动将策略应用到 overlay。

此类型不渲染焦点作用域，也不实现 Tab / Shift+Tab 约束、嵌套 trap 所有权、移除或销毁清理、保存并恢复精确 opener 焦点；这些行为需要使用方另行实现。下方示例仅显示标志值，Gallery 的 Previous/Next 按钮也只是手动移动焦点。

## Policy

### 效果

::Demo{component="FocusTrapPolicy"}::

### 代码

```rust src="focus_trap/policy.rs"
```
