# TreeSelect

`TreeSelect` 将树形层级数据放入选择器面板中，适合权限、目录、组织架构和组件分类选择。

## 展开与选择

分支默认展开。点击箭头切换展开状态，点击节点标签选择。展开面板并聚焦触发器后，用上下方向键移到分支，用左右方向键收起或展开，用 Enter 选择。折叠分支会保留其下已经选中的节点。

## 单选

### 效果

::Demo{component="TreeSelectSingle"}::

### 代码

```rust src="tree_select/single.rs"
```

## 多选与禁用节点

### 效果

::Demo{component="TreeSelectMultiple"}::

### 代码

```rust src="tree_select/multiple.rs"
```

## 搜索过滤

搜索会临时展开匹配节点的路径。清空搜索框会恢复原有的展开状态，搜索和清空都不会改动已选节点。搜索框保留方向键的光标移动功能。

移除 `TreeSelect` 的最后一个持有者后，内部搜索框的回调不会继续持有该选择器。

### 效果

::Demo{component="TreeSelectFilterable"}::

### 代码

```rust src="tree_select/filterable.rs"
```
