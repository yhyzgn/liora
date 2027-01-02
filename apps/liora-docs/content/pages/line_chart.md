# LineChart

`LineChart` 是 P10 统计图阶段的第一个原生图表控件，使用 GPUI `canvas`、`PathBuilder` 与 `paint_path` 绘制趋势线，并复用 Liora 的主题、图例、空状态和原生 hover tooltip。

## 基础趋势 + hover tooltip

### 效果

::Demo{component="LineChartBasic"}::

### 代码

```rust src="line_chart/basic.rs"
```

## 多序列

### 效果

::Demo{component="LineChartMulti"}::

### 代码

```rust src="line_chart/multi.rs"
```

## 空数据

### 效果

::Demo{component="LineChartEmpty"}::

### 代码

```rust src="line_chart/empty.rs"
```

## 自定义样式与标签

### 效果

::Demo{component="LineChartCustom"}::

### 代码

```rust src="line_chart/custom.rs"
```

## 每条线独立样式（关闭 tooltip）

### 效果

::Demo{component="LineChartLineStyles"}::

### 代码

```rust src="line_chart/line_styles.rs"
```


## 大数据降采样

降采样只限制绘制点。悬停按原始索引定位，即使该点省略了标记，也能读到原值。

长序列默认使用 min/max bucket 采样保留首尾与局部峰谷；同时可以分别限制渲染点、x 轴标签和数值标签数量，避免 dense 页面因全量文本/点位准备产生卡顿。

### 效果

::Demo{component="LineChartDownsample"}::

### 代码

```rust src="line_chart/downsample.rs"
```

## 实时流式曲线（LineChart::stream）

使用 `LineChart::stream(capacity, cx)` 创建有状态环形缓冲流式折线图，支持 60fps 亚像素连续左滑滚动、鼠标悬停自动暂停采样与浮层逐序列数值读数。

### 效果

::Demo{component="LineChartStream"}::

### 代码

```rust src="line_chart/stream.rs"
```
