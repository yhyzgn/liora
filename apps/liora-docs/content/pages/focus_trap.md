# FocusTrap

`FocusTrap` 仅保存焦点策略数据：是否启用 trap、关闭时是否恢复焦点、是否允许 Escape 关闭。创建或修改此值不会自动将策略应用到 overlay。

此类型不渲染焦点作用域，也不实现 Tab / Shift+Tab 约束、嵌套 trap 所有权、移除或销毁清理、保存并恢复精确 opener 焦点；这些行为需要使用方另行实现。下方示例仅显示标志值，Gallery 的 Previous/Next 按钮也只是手动移动焦点。

## 运行时归属

内置叠层的运行时行为由 `Dialog` / `Drawer` 自身负责，而不是由此策略值安装。当前两者均不接收 `FocusTrap` 参数，修改这些标志不会改变已打开的叠层。

Dialog 的挂载焦点、Escape 关闭及 opener 焦点恢复由 `DialogView` 与 `Dialog` 管理；所属窗口、叠层栈和窗口关闭清理由 `liora-core` 的 modal 基础设施管理。Tab 边界、嵌套所有权、移除清理和精确焦点恢复应在实际叠层上验证，不能从策略标志或手动 Previous/Next 示例推断已实现。Drawer 的行为同样以其自身接口和实际挂载结果为准。

## Policy

### 效果

::Demo{component="FocusTrapPolicy"}::

### 代码

```rust src="focus_trap/policy.rs"
```
