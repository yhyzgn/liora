# Skeleton

`Skeleton` 在页面数据加载期间展示结构化占位，减少内容突然出现带来的跳动感。

默认段落每行高 16 px，行间距为 0.75 rem。让加载后的内容沿用同样的行高和间距，可以保持下一节的位置。每段共用一次明暗变化，设为 `.animated(false)` 或启用减少动态效果后保持静止。自定义模板自行安排动效和尺寸，加载结束后只显示 `.child(...)` 提供的内容。

## 基础用法

### 效果

::Demo{component="SkeletonBasic"}::

### 代码

```rust src="skeleton/basic.rs"
```

## 常见占位类型

### 效果

::Demo{component="SkeletonVariants"}::

### 代码

```rust src="skeleton/variants.rs"
```

## 自定义模板

### 效果

::Demo{component="SkeletonTemplate"}::

### 代码

```rust src="skeleton/template.rs"
```
