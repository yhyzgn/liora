# Statistic

`Statistic` 用于展示重点数值，可组合前缀、后缀、图标和不同布局。

标题和数值分别导出原生文字语义，不新增 Tab 停靠点；前后缀继续保留各自的组件语义，这不等于已完成真实屏幕阅读器验证

默认身份来自构造位置，更新标题或数值不会改变身份；在循环或共享工厂中构造多个实例时，为每个实例指定不同且稳定的 `.id("metric-users")`

## 基础用法

### 效果

::Demo{component="StatisticBasic"}::

### 代码

```rust src="statistic/basic.rs"
```

## 自定义前缀/后缀

### 效果

::Demo{component="StatisticAffix"}::

### 代码

```rust src="statistic/affix.rs"
```

## 内置图标

### 效果

::Demo{component="StatisticIcons"}::

### 代码

```rust src="statistic/icons.rs"
```

## 水平布局

### 效果

::Demo{component="StatisticLayout"}::

### 代码

```rust src="statistic/layout.rs"
```
