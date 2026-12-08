# Collapse

`Collapse` 用于将多段内容收纳在折叠面板中，降低长页面的信息密度

标题提供原生按钮名称与展开状态；Tab / Shift+Tab 在标题和已展开内容之间移动，Enter / Space 展开或收起，修饰键组合和持续按住不会重复切换

## 基础用法

多个面板可以独立展开与收起。

### 效果

::Demo{component="CollapseBasic"}::

### 代码

```rust src="collapse/basic.rs"
```

## 手风琴模式

调用 `accordion()` 后，同一时间只保留一个面板展开。

### 效果

::Demo{component="CollapseAccordion"}::

### 代码

```rust src="collapse/accordion.rs"
```
