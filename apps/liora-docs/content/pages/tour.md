# Tour

`Tour` 用顶层浮层引导用户理解界面关键区域。它不是普通页面组件，不能作为子元素嵌入文档流；正确用法是通过 `Tour::show(cx)` 进入 Liora active modal layer，在当前窗口上方显示遮罩、步骤卡片和前进/后退/完成操作。

## 基础引导

在宿主视图中用 `cx.new(|_| Anchor::new(gpui::ScrollHandle::new()))` 创建并保留一个实体，传给下方的 `file_tour`。用 `AnchorTarget` 包住控件，再通过 `Tour::anchor` 关联同一实体。`TourStep::target` 使用当前窗口内唯一的目标名称。聚光区只显示可见部分，仍会挡住点击。目标完全裁出或卸载时，引导按关闭路径退出，即使禁用了 Esc 也会释放遮罩。

四个方向的卡片贴近目标，空间不足时由 GPUI 尝试翻转。`Center` 保持窗口居中。省略 `anchor` 时，目标名称仍作为文字提示，卡片按窗口方位布局。

### 效果

::Demo{component="Tour"}::

### 代码

```rust src="tour/basic.rs"
```

### 键盘和焦点

打开后按 Tab 到关闭按钮，按 Shift+Tab 到主动作。继续按 Tab 或 Shift+Tab 在关闭、上一步和主动作间循环，跳过禁用项。空格和回车在释放时执行，退回首步时焦点转到“下一步”。关闭按钮也可按住后拖出取消。退出引导时，如果焦点仍在浮层内，会回到启动控件。

## 从中间步骤开始

`active_index` 设置初始步骤，后续前进/后退由 Tour 浮层自身推进，同时触发 `on_change`。

如果宿主需要查询后退目标，`previous_index()` 在第一步或没有步骤时返回 `None`。

### 效果

::Demo{component="TourMiddle"}::

### 代码

```rust src="tour/middle.rs"
```

## 透明遮罩模式

`show_mask(false)` 不显示半透明遮罩，但仍是窗口顶层浮层；`close_on_click_outside(true)` 可允许点击浮层外部关闭。

### 效果

::Demo{component="TourNoMask"}::

### 代码

```rust src="tour/no_mask.rs"
```

## 受控关闭策略

默认 Tour 支持 ESC 关闭，外部点击关闭默认关闭以避免误触中断引导。需要强制用户点击关闭或完成按钮时，可同时设置 `close_on_escape(false)` 与 `close_on_click_outside(false)`。

### 效果

::Demo{component="TourClosePolicy"}::

### 代码

```rust src="tour/close_policy.rs"
```
