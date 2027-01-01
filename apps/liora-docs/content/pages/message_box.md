# MessageBox

用于原生模态确认或提示。调用会立即返回；需要在用户确认后执行的操作应放入 `confirm` 回调。普通非阻塞反馈优先使用 Message/Toast。

## Alert 与 Confirm

`alert` / `confirm` 是常用快捷入口，适合简单提示与确认流程。

Open Confirm 模拟放弃草稿。按 Shift+Tab 可从初始焦点移到确认按钮。松开 Enter 时，只有当前窗口最上层的确认框可以提交。原框先关闭，回调再打开结果提示。按住按键或在等待松键时弹出其他对话框，都不会重复提交。示例不会修改文件。

### 效果

::Demo{component="MessageBoxBasic"}::

### 代码

```rust src="message_box/basic.rs"
```

## 手动关闭策略

禁用点击遮罩关闭与 ESC 关闭后，仍可使用对话框按钮或标题栏关闭按钮。点击标题栏关闭按钮不会执行确认回调。

### 效果

::Demo{component="MessageBoxManualClose"}::

### 代码

```rust src="message_box/manual_close.rs"
```
