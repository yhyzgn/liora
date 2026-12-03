# Sparkline

`Sparkline` 是紧凑型迷你趋势图，适合放在指标卡片、表格单元格、列表项和 Dashboard 摘要中。它复用 P10 图表线型能力，支持趋势色、正负色、区域填充、0 基线、平滑曲线、虚线/点线和最后一个点标记。

## 基础趋势

### 效果

::Demo{component="SparklineBasic"}::

### 代码

```rust src="sparkline/basic.rs"
```

## 指标卡片

### 效果

::Demo{component="SparklineCards"}::

### 代码

```rust src="sparkline/cards.rs"
```

## 区域填充与基线

### 效果

::Demo{component="SparklineArea"}::

### 代码

```rust src="sparkline/area.rs"
```

## 线型

### 效果

::Demo{component="SparklineStyles"}::

### 代码

```rust src="sparkline/styles.rs"
```


## 长趋势降采样

### 效果

::Demo{component="SparklineDownsample"}::

### 代码

```rust src="sparkline/downsample.rs"
```

## 微小非零范围

非零次正规数跨度仍映射到完整趋势高度；只有相等端点才展开范围。有限极大值也使用相同的线性映射。

### 效果

::Demo{component="SparklineTiny"}::

### 代码

```rust src="sparkline/tiny.rs"
```
