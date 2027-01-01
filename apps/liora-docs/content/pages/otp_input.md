# OtpInput

`OtpInput` 用固定长度格子承载一次性验证码、PIN 或设备配对码。它不是静态展示：点击格子会定位光标，键盘输入、退格、粘贴和选择行为复用 Liora `Input` 编辑管线。

## 可输入验证码

整段粘贴会去掉空白并截取指定格数。只有处理后的值发生变化才触发一次 `on_change`，可在回调中用 `value.chars().count() == 6` 判断默认六格是否填满。重复粘贴同一码不会再次提交。点击中间格替换字符后，退格会删除刚输入的字符。需要在回调中更新当前控件时，用 `cx.defer` 等待 GPUI 释放当前借用。

### 效果

::Demo{component="OtpInputInteractive"}::

### 代码

```rust src="otp_input/interactive.rs"
```

## Masked PIN

`masked(true)` 用圆点隐藏已填字符，并沿用密码输入的选区复制限制：复制不会将 PIN 写入剪贴板。`masked(false)` 恢复普通选区复制；禁用状态不接受用户编辑。

### 效果

::Demo{component="OtpInputMasked"}::

### 代码

```rust src="otp_input/masked.rs"
```

## 状态和尺寸

### 效果

::Demo{component="OtpInputStates"}::

### 代码

```rust src="otp_input/states.rs"
```
