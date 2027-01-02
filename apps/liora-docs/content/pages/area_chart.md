# AreaChart

`AreaChart` 使用 GPUI 原生 `PathBuilder` 填充路径绘制面积趋势图，适合展示趋势规模、累计流量和多渠道构成。它不是 Web 图表封装，所有绘制都发生在 GPUI 的原生绘制管线中；Overlay 模式支持最近点 hover tooltip。

## 基础面积

### 效果

::Demo{component="AreaChartBasic"}::

### 代码

```rust src="area_chart/basic.rs"
```

## 多序列叠加 + hover tooltip

### 效果

::Demo{component="AreaChartOverlay"}::

### 代码

```rust src="area_chart/overlay.rs"
```

## 堆叠面积

同一索引的正值和负值分别从零向上、向下累计，与自动 y 轴范围使用同一套正负堆叠约定。例如 `+10、-5、+2` 的三条色带依次为 `0→10、0→-5、10→12`，不会让负值覆盖正向面积。不同长度的系列仍按原始索引对齐，缺失或非有限点按零处理；这里不按标签文本合并系列。

堆叠模式继续不显示 hover tooltip；最近点命中仅用于 Overlay 模式，原始系列顺序、名称和数值保持不变。

### 效果

::Demo{component="AreaChartStacked"}::

### 代码

```rust src="area_chart/stacked.rs"
```

## 平滑面积与标签配置

### 效果

::Demo{component="AreaChartCustom"}::

### 代码

```rust src="area_chart/custom.rs"
```


## 大数据降采样

显式设置 `y_domain` 时，叠加和堆叠面积的上下边界都限制在绘图区内。叠加模式的提示仍显示原始值。

长序列默认使用 min/max bucket 采样保留首尾与局部峰谷；同时可以分别限制渲染点、x 轴标签和数值标签数量，避免 dense 页面因全量文本/点位准备产生卡顿。

### 效果

::Demo{component="AreaChartDownsample"}::

### 代码

```rust src="area_chart/downsample.rs"
```

## 有限极端堆叠

正负堆叠分别累计，超出 `f64` 可表示范围时截到有限边界；后续同方向色带可能退化，不代表任意精度累计。降采样按绝对量保留正负抵消的尖峰，不再用相消后的净值隐藏它们。百分比与总值标签不使用几何截断值。

### 效果

::Demo{component="AreaChartExtreme"}::

### 代码

```rust src="area_chart/extreme.rs"
```
