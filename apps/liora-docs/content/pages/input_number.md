# InputNumber

`InputNumber` 用于输入受约束的数值，支持范围、步进、精度和控制按钮布局。

手动输入的有效数值会同步至步进状态和变更回调；编辑中的负号、小数点和末尾小数点保留到失焦或步进时再格式化。精度范围内存在可表示值时，数值向内限制于该范围；否则保留范围内的精确值并显示精确文本。

按 Tab 聚焦输入框后，按 ↑ 增加一步，按 ↓ 减少一步。输入法组合期间保留方向键供输入法使用。两种布局的按钮都在按下并在同一按钮内松开时步进，拖到按钮外松开可取消。

数值发生变化后，控件会先结束自身更新，再调用 `on_change`。宿主可以在回调中通过弱引用访问或更新同一控件。到达边界后继续按同向键不会重复通知。

## 基础范围

### 效果

::Demo{component="InputNumberBasic"}::

### 代码

```rust src="input_number/basic.rs"
```

## 右侧控制按钮

### 效果

::Demo{component="InputNumberVertical"}::

### 代码

```rust src="input_number/vertical.rs"
```

## 精度与步进

### 效果

::Demo{component="InputNumberPrecision"}::

### 代码

```rust src="input_number/precision.rs"
```
