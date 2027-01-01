# Transfer

在两个列表之间移动条目，适合权限分配、人员选择、城市/角色迁移等场景。

## 基础用法

通过 `target_keys` 指定右侧已选项，通过 `checked_source_keys` 预先勾选源列表项。相同条目键以第一个定义为准。

Tab 和 Shift+Tab 可在可用行与移动按钮间导航。空格或回车勾选一行或执行批量移动。移动后焦点落在反向按钮，原勾选状态会跟随条目移到另一栏。鼠标在原控件内松手才生效。

移入按勾选顺序追加，移回按目标列表顺序处理。每次成功移动只调用一次 `on_change`，参数是更新后的完整目标键顺序。

### 效果

::Demo{component="TransferBasic"}::

### 代码

```rust src="transfer/basic.rs"
```

## 可过滤列表

开启 `filterable(true)` 后会显示当前查询。宿主可以用自己的输入控件收集查询并分别通过 `source_filter` 和 `target_filter` 传入，按键、标题或说明匹配。

### 效果

::Demo{component="TransferFilterable"}::

### 代码

```rust src="transfer/filterable.rs"
```

## 禁用项

禁用条目不可勾选或移动，已在目标列表中的禁用项仍会保留。

### 效果

::Demo{component="TransferDisabled"}::

### 代码

```rust src="transfer/disabled.rs"
```
