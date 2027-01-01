# Slider

`Slider` 用于在连续或离散范围内选择数值

步进网格以范围下界为起点，吸附后仍限制于范围内，两个端点均可到达；反向边界按大小排序，非有限边界和非正或非有限步长保留默认设置

通过 Tab / Shift+Tab 进入或离开滑块，方向键按一个步长立即更新，Home / End 到达范围端点；修饰键组合不改变值，端点重复按键不重复触发回调

拖动期间即时更新，移出轨道时限制到两端，松开后停止跟随。`on_change` 在新值写入且实体借用归还后同步触发，宿主可以通过 `Slider::value()` 重读状态，也可以更新同一实体。重复吸附到同一值时不派发。

使用 `.aria_label(...)` 提供可读名称；原生辅助技术可读取数值、范围、步长和水平朝向，禁用滑块跳过 Tab，点击不会取得焦点，也不响应键盘或指针修改

## 基础滑块

### 效果

::Demo{component="SliderBasic"}::

### 代码

```rust src="slider/basic.rs"
```

## 步进滑块

### 效果

::Demo{component="SliderStep"}::

### 代码

```rust src="slider/step.rs"
```

## 禁用滑块

### 效果

::Demo{component="SliderDisabled"}::

### 代码

```rust
let disabled = cx.new(|cx| {
    Slider::new(50.0, cx)
        .disabled(true)
        .aria_label("Disabled slider")
});
```
