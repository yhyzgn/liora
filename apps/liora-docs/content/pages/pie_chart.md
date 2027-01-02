# PieChart

`PieChart` 使用 GPUI 原生扇区路径绘制分类占比，适合展示份额分布、构成比例和分类统计。数值标注默认显示为 `值 / 总数 (百分比)`，可通过 `show_percentage_labels(false)` 关闭百分比，通过 `percentage_decimals(n)` 控制百分比小数位，也可以用 `value_label_content(...)` 自由选择数量、百分比或数量/总数；`value_label_placement(...)` 支持内部、外部自由排列和外部两侧对齐，扇区过小时默认会用折线引导到外部标注，阈值可通过 `outside_label_threshold_degrees(deg)` 调整。默认开启原生 hover tooltip，命中逻辑按极坐标扇区计算，可通过 `tooltip_hit_radius(px(...))` 放宽边界命中，或用 `show_tooltip(false)` 关闭。

扇区绘制与命中共享同一套角度计算：每个系列仍取首个有限数据点，只有大于零的值参与权重；`NaN`、正负无穷、零和负权重不生成扇区。计算时先按最大权重缩放，因此极小的正权重总和不会被当作零，多个巨大有限权重的总和溢出也不会破坏扇区比例；没有正权重时不绘制、也不命中任何扇区。

每个系列可通过 `ChartSeries::fill_color(...)` 指定扇区颜色，并同步用于图例色块；同时设置 `color(...)` 时，`fill_color(...)` 优先，未设置时依次回退到 `color(...)` 和主题调色板。下方自定义示例同时设置红色 `color` 与蓝色 `fill_color`，Desktop 扇区及图例仍显示蓝色。

命中结果保留首个有限数据点在原系列中的索引。角度精度不足以区分两个相邻边界时，不重复绘制同一位置的标签。

## 基础饼图

### 效果

::Demo{component="PieChart"}::

### 代码

```rust src="pie_chart/basic.rs"
```

## 外部自由标注与百分比

### 效果

::Demo{component="PieChartCustom"}::

### 代码

```rust src="pie_chart/custom.rs"
```
