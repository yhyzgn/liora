# Watermark

`Watermark` 为任意 GPUI 原生内容添加文字水印，适合文档预览、设计稿、导出截图或敏感信息区域。

## 内容状态与稳定标识

更新水印文字或样式不会重建内容的标识路径，因此交互子元素可以保留焦点和局部状态。默认标识由 `Watermark::new` 的调用位置确定，不依赖文字或样式。

在同一工厂函数或循环内创建多个水印时，请为每个实例设置唯一且稳定的 `.id(...)`；重新渲染时保持该值不变，不要使用会变化的水印文字作为标识。

覆盖模式的 `.density(rows, columns)` 指定水印总数，窄容器会根据实际宽度换行。绘制时跳过可视区域外的水印，文字更新后仅保留当前实例的新图形。水印层不会拦截下方内容的点击。

## 覆盖水印

### 效果

::Demo{component="WatermarkCover"}::

### 代码

```rust src="watermark/cover.rs"
```

## 页眉/页脚水印

### 效果

::Demo{component="WatermarkHeader"}::

### 代码

```rust src="watermark/header.rs"
```

## 自定义旋转、倾斜、旋转中心与密度

### 效果

::Demo{component="WatermarkCustom"}::

### 代码

```rust src="watermark/custom.rs"
```

- `.rotate(degrees)` 设置实际旋转角度，单位为度；默认 `-22°`。
- `.skew(x_degrees, y_degrees)` 设置双轴错切（倾斜）角度。
- `.rotation_center(x, y)` 设置每块水印文字的变换中心；使用 `0..=1` 归一化坐标，默认 `(0.5, 0.5)` 为中心，`(0.0, 0.0)` 为左上角。
- 变换仅影响水印，不改变内容布局；超出内容区域的水印会被裁剪。
