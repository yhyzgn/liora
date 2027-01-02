# Timer

`Timer` 用于展示正向计时、倒计时和单位换算结果。默认仍可作为受控展示组件使用；调用 `.start()` / `.running(true)` 后会自动刷新并动态计时，同时保留 `snapshot`、`elapsed_as`、`remaining_as` 等结果读取 API。

原生辅助技术可读取以标题命名的计时器及其当前格式化读数（含已启用的单位），前缀和后缀分别导出。不增加 Tab 停靠点，也不在每次刷新时主动播报。

正向计时和倒计时示例提供 Start / Pause / Resume / Reset：Pause 由宿主读取 `snapshot().elapsed` 并重建静止显示；Resume 以保存的已用时创建新 Timer，保留倒计时总时长；Reset 清零已用时并停止。已结束的倒计时只能 Reset 后再次 Start。

Start / Pause / Resume 共用同一个按钮身份，切换文字时保持键盘焦点。倒计时结束后，禁用按钮不参与 Tab 导航。

宿主必须保存返回的 `AnyView`，在渲染时克隆该视图，而不是每次创建。每次运行保留同一个 Timer 并克隆渲染；恢复时使用新 Timer 的唯一身份，沿用暂停时保存的已用时。仅调用 `.paused()` 不会自动保存运行时长。

运行中的计时器可用 `.tick_interval(Duration::from_millis(50))` 设置刷新调度间隔；默认值为 250ms，最小值为 16ms。同一窗口共享最早的待刷新时刻，因此较快的计时器也可能让较慢的计时器提前刷新。仍在渲染的运行中计时器会安排下一次刷新；暂停、结束或移除的计时器不再续约，已关闭窗口的注册在已有待刷新任务执行后回收。同一窗口内其他运行中的计时器仍可继续调度刷新。

超出平台单调时钟可表示范围的间隔不会安排新刷新，也不会取消已有的其他计时器刷新。保留的 Timer 首次渲染沿用原始起点，不会把已经完成的倒计时重新启动。默认生成的起点由 Timer 及其克隆共同持有，最后一个实例释放时回收。显式调用 `.id(...)` 会在应用内跨实例复用起点，保留至应用退出。独立运行请使用默认身份。

刷新间隔只控制重绘。计时值基于单调时钟，错过多次刷新后按实际经过的时间显示。字体支持且宿主未指定其他字体特性时，数值请求等宽数字（tnum）。

## 正向计时

### 效果

::Demo{component="TimerCountUp"}::

### 代码

```rust src="timer/count_up.rs"
```

## 倒计时

Gallery 与 Docs 的实操倒计时从 10 秒开始、按秒显示，便于短时间内观察完成后的按钮禁用状态与 Reset 后重新开始。

### 效果

::Demo{component="TimerCountDown"}::

### 代码

```rust src="timer/count_down.rs"
```

## 单位与紧凑模式

### 效果

::Demo{component="TimerUnits"}::

### 代码

```rust src="timer/units.rs"
```

## 读取计时结果

### 效果

::Demo{component="TimerResult"}::

### 代码

```rust src="timer/result.rs"
```

## 时钟格式

### 效果

::Demo{component="TimerClock"}::

### 代码

```rust src="timer/clock.rs"
```

## 宿主状态与按钮（两个示例共用）

以下是上方正向计时与倒计时示例实际使用的原生 GPUI 宿主；按钮回调通过 `cx.listener` 弱引用宿主，页面关闭后不保留宿主。

```rust src="timer/controls.rs"
```
