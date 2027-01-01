# InputTag

`InputTag` 组合了 `Input` 与 `TagFlow`，用于输入 token、技能、筛选条件等可删除标签。

在输入框中按 Enter 添加标签。按 Tab 聚焦标签的关闭按钮后，可用 Enter 或空格删除。删除后，只要还有空位，焦点就回到输入框，可以接着输入。达到数量上限后，删除标签可恢复输入。

用户成功添加或删除后，`on_change` 会收到当前标签的快照。回调可以通过弱引用读取或更新同一个 `InputTag`。直接调用 `add_tag` 和 `remove_tag` 不会触发通知。

## 基础输入标签

### 效果

::Demo{component="InputTagBasic"}::

### 代码

```rust src="input_tag/basic.rs"
```

## 限制数量

### 效果

::Demo{component="InputTagLimited"}::

### 代码

```rust src="input_tag/limited.rs"
```

## 允许重复

### 效果

::Demo{component="InputTagDuplicates"}::

### 代码

```rust src="input_tag/duplicates.rs"
```
