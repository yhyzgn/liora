# RingChart

`RingChart` 是带中心留空的饼图版本，适合 KPI 占比、进度型统计和更紧凑的分布展示。数值标注默认显示为 `值 / 总数 (百分比)`，支持 `show_percentage_labels(false)`、`percentage_decimals(n)`、`value_label_content(...)`、`value_label_placement(...)` 与 `outside_label_threshold_degrees(deg)`，小扇区会自动切换为外部折线标注以避免文字挤压。默认开启原生 hover tooltip，命中逻辑按圆环分段计算并排除内圆空洞，可通过 `tooltip_hit_radius(px(...))` 或 `show_tooltip(false)` 配置。

圆环分段与饼图使用相同的绘制及命中角度计算：每个系列仍取首个有限数据点，只有大于零的值参与权重；`NaN`、正负无穷、零和负权重不生成分段。按最大权重缩放后再计算比例，既保留极小的正权重，也避免巨大有限权重求和溢出。没有正权重时不绘制、也不命中任何分段；内圆空洞的命中规则保持不变。

每个系列可通过 `ChartSeries::fill_color(...)` 指定圆环分段颜色，普通图例和外置图例同步使用该颜色；同时设置 `color(...)` 时，`fill_color(...)` 优先，未设置时依次回退到 `color(...)` 和主题调色板。下方自定义及外置图例示例同时设置红色 `color` 与蓝色 `fill_color`，Desktop 分段及图例仍显示蓝色。

`height(px(...))` 设置圆环画布高度；垂直外置图例位于左侧或右侧时都会保留该高度，并使用相同宽度保持圆形。下方外置图例示例配置为 340px，hover 命中仍按实际画布计算并排除内圆空洞。

## 基础圆环

### 效果

::Demo{component="RingChart"}::

### 代码

```rust src="ring_chart/basic.rs"
```

## 两侧对齐外部标注

### 效果

::Demo{component="RingChartCustom"}::

### 代码

```rust src="ring_chart/custom.rs"
```

## 图例与比例值完全外置

圆环内部不绘制文字，也不绘制折线引导；标签统一放在图例区域。图例支持水平排列，也支持垂直放在图形左侧或右侧；可通过 `max_items` 只展示前 N 项，并可通过 `ChartValueLabelContent` 选择显示数量、百分比或数量/总数/百分比组合。

### 效果

::Demo{component="RingChartExternal"}::

### 代码

```rust src="ring_chart/external.rs"
```
