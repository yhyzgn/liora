# CandlestickChart

`CandlestickChart` 使用 GPUI 原生 `canvas` 绘制 OHLC 蜡烛图。它适合金融行情、交易终端、价格区间监控、库存高低水位等需要同时表达 open/high/low/close 的场景。

## 基础 OHLC + hover tooltip

### 效果

::Demo{component="CandlestickChartBasic"}::

### 代码

```rust src="candlestick_chart/basic.rs"
```

## 自定义涨跌色与实体宽度

### 效果

::Demo{component="CandlestickChartCustom"}::

### 代码

```rust src="candlestick_chart/custom.rs"
```

## 密集数据降采样 + 收盘价标签

自动纵轴范围取自全部有效数据。设置 `max_render_points` 至少为 4 时，降采样保留首尾、最高价和最低价对应的原始蜡烛。上限为 3 时优先保留首尾，另外一根可能无法同时覆盖两个极值。

### 效果

::Demo{component="CandlestickChartDense"}::

### 代码

```rust src="candlestick_chart/dense.rs"
```

## 有限极端 OHLC

自动范围的留白保持有限；微小但非零的范围不再按零跨度展开。绘制与 hover 命中使用相同数值映射。

### 效果

::Demo{component="CandlestickChartExtreme"}::

### 代码

```rust src="candlestick_chart/extreme.rs"
```
