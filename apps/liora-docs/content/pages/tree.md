# Tree

树形控件用于展示层级数据，支持展开/折叠、节点选择、多选和勾选样式。

## 基础层级

用 `TreeNode::child` 构建嵌套节点，点击有子节点的行可展开或折叠。

### 效果

::Demo{component="TreeBasic"}::

### 代码

```rust src="tree/basic.rs"
```

## 勾选与多选

`show_checkbox(true)` 展示复选框，`multiple(true)` 允许多个节点同时选中，节点点击回调可同步业务状态。点击复选框切换该节点的选中状态，每次点击只回调一次，不会展开节点或联动父子节点；单选模式下勾选另一节点会替换当前选择，再次点击已勾选的复选框可取消选择。
复选框可通过 Tab / Shift+Tab 聚焦，Space 或 Enter 切换选中状态；组件设置节点名称、原生复选框角色和勾选状态。这是组件语义，不代表已验证平台辅助技术实际暴露或读屏宣布，原生 AT 验证仍待完成。

### 效果

::Demo{component="TreeCheckable"}::

### 代码

```rust src="tree/checkable.rs"
```
