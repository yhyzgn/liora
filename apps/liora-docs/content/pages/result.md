# Result

`Result` 用于在任务完成后展示成功、警告、错误或信息结果，并可附带后续操作。

标题和说明按容器宽度居中换行。把主要操作和次要操作放进允许换行的容器，例如在 `extra` 里使用 `Space::new().wrap().gap_md()`。详情可以按需展开，保持操作按钮的标识和顺序稳定，方便键盘继续操作。

## 成功状态

### 效果

::Demo{component="ResultSuccess"}::

### 代码

```rust src="result/success.rs"
```

## 其他状态

### 效果

::Demo{component="ResultStatuses"}::

### 代码

```rust src="result/statuses.rs"
```
