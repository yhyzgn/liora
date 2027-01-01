# Spinner

`Spinner` 是独立的细粒度加载图标，适合嵌入按钮、状态栏、列表行、工具栏和卡片局部刷新。它只表达“小范围仍在进行中”，不替代 `Loading` 的遮罩式页面等待。

默认颜色读取当前主题的主色；显式 `.color(...)` 优先。主题变化后按当前配置重新构造，不缓存旧主题颜色。GPUI 在场景中旋转 SVG，每 900 毫秒一圈，多个实例使用同一个时钟。图标完全移出裁切区后不再参与动画，滚回时跟随当前相位。启用减少动态效果时保留静态图标。

## 尺寸与图标

默认尺寸为 16 px，`.small()` 和 `.large()` 分别为 12 px 与 24 px，自定义尺寸最低为 8 px。Spinner 使用指定尺寸绘制，SVG 蒙版由 GPUI 采样。Gallery 的 Size comparison 将 14、24、32 px 的 Spinner 与同尺寸静态图标并排展示。使用减少动效模式时，可以直接比较两者的尺寸与对齐。

### 效果

::Demo{component="SpinnerSizes"}::

### 代码

```rust src="spinner/sizes.rs"
```

## 语义颜色

### 效果

::Demo{component="SpinnerColors"}::

### 代码

```rust src="spinner/colors.rs"
```

## 组合场景

### 效果

::Demo{component="SpinnerComposition"}::

### 代码

```rust src="spinner/composition.rs"
```

## Native spring 原生弹簧动效

下面与 Gallery 共用同一有状态示例。点击 `Toggle spring target` 改变间距，动画中再次点击可重定向；相同 element ID 保留当前位置和速度。`Remove spring` 卸载动画行，`Restore spring` 重新挂载；新挂载默认从当前目标开始，不继承已卸载元素的运动状态。

状态文字显示当前目标间距（8 px / 48 px）和动画行是否已挂载；隐藏时该行不参与渲染，Gallery 中其他 Spinner 仍可继续旋转。这不是帧耗时或资源释放的测量结论。

`MotionSpring::Gentle` 和 `Snappy` 为临界阻尼，`Bouncy` 允许过冲；不要将有过冲的弹簧直接用于必须保持在固定范围内的值。入口动画可显式 `.from(...)`；原生 spring 遵守宿主的 `App::set_reduce_motion`，示例不会改写全局减少动效设置。实际帧耗时、可见运动与卸载停止需要独立原生采样，不由静态画面证明。

### 效果

::Demo{component="SpinnerSpring"}::

### 代码

```rust src="spinner/spring.rs"
```
