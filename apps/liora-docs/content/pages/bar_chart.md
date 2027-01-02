# BarChart

`BarChart` 使用 GPUI 原生 `canvas` 与 `paint_quad` 绘制分类柱状图，适合展示分类对比、分组对比和构成堆叠。它复用 P10 图表基础设施中的 `ChartSeries`、`ChartPoint`、比例尺、坐标轴、主题色板和原生 hover tooltip。

## 基础分组 + hover tooltip

### 效果

::Demo{component="BarChartBasic"}::

### 代码

```rust src="bar_chart/basic.rs"
```

## 多序列分组（矩形 hit testing）

### 效果

::Demo{component="BarChartGrouped"}::

### 代码

```rust src="bar_chart/grouped.rs"
```

## 全负值与零基线

分组柱状图的自动范围同时包含数据和零。`[-2, -1]` 自动得到 `[-2, 0]`，两根柱从零向下绘制，第二根保持第一根一半的高度；hover 命中范围采用同一套纵轴范围。全正值与正负混合值仍使用原有的零基线行为。显式 `.y_domain(min, max)` 继续沿用原有标准化规则，不会因为全负值自动把上界改为零。

### 效果

::Demo{component="BarChartNegative"}::

### 代码

```rust src="bar_chart/negative.rs"
```

## 渐变柱体

### 效果

::Demo{component="BarChartGradient"}::

### 代码

```rust src="bar_chart/gradient.rs"
```

## 逐根柱渐变

### 效果

::Demo{component="BarChartPerBarGradient"}::

### 代码

```rust src="bar_chart/per_bar_gradient.rs"
```

## 堆叠柱状图（分段 hover）

### 效果

::Demo{component="BarChartStacked"}::

### 代码

```rust src="bar_chart/stacked.rs"
```

## 颜色、间距与标签内容

柱宽和间距受每个分类的可用空间限制。分类密集时，柱体和命中区域可以窄于一个逻辑像素，避免与相邻分类重叠。

### 效果

::Demo{component="BarChartCustom"}::

### 代码

```rust src="bar_chart/custom.rs"
```

## 独立柱状图 / 迷你指标

固定柱宽/间距时会按内容宽度紧凑展示，不再把少量柱子强行铺满整行。

### 效果

::Demo{component="BarChartStandalone"}::

### 代码

```rust src="bar_chart/standalone.rs"
```

## 迷你指标多风格（可关闭 tooltip）

### 效果

::Demo{component="BarChartStandaloneStyles"}::

### 代码

```rust src="bar_chart/standalone_styles.rs"
```
