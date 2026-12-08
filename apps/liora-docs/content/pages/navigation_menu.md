# NavigationMenu

导航菜单用于表达页面结构与当前业务位置。Liora NavigationMenu 支持水平、垂直和折叠模式，并可配置 ESC 关闭子菜单浮层。

菜单项与子菜单开关是原生 Tab 停靠点，可用 Enter 或 Space 激活；指针选择保持可用。所有模式均向辅助技术提供完整名称的按钮，当前菜单项报告当前页状态，子菜单开关报告实际展开状态（折叠模式仍保留完整名称）。水平与折叠子菜单浮层保留嵌套子菜单和分组，并按垂直列表呈现；组件不引入方向键导航管理器。

已打开的水平与折叠子菜单浮层跟随当前主题更新，无需关闭后重新打开

垂直 `NavigationMenu` 默认不创建内部滚动区。放进 `Sidebar` 时由
`Sidebar::scrollable()` 统一管理滚动；如果菜单需要在独立的有界容器内滚动，
再显式调用 `NavigationMenu::scrollable()`。避免同时启用两层垂直滚动。

## 水平模式

适合窗口顶部导航。`on_select` 会返回当前激活的菜单项 id，业务可据此切换内容区域。

### 效果

::Demo{component="NavigationMenuHorizontal"}::

### 代码

```rust src="navigation_menu/horizontal.rs"
```

## 垂直模式

适合左侧导航。子菜单和分组可表达更深的业务层级。

### 效果

::Demo{component="NavigationMenuVertical"}::

### 代码

```rust src="navigation_menu/vertical.rs"
```

## 折叠模式

适合紧凑侧栏，只保留图标宽度，子菜单仍通过原生浮层展开。

### 效果

::Demo{component="NavigationMenuCollapsed"}::

### 代码

```rust src="navigation_menu/collapsed.rs"
```
