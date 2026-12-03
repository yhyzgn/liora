# OtpInput

`OtpInput` 用固定长度格子承载一次性验证码、PIN 或设备配对码。它不是静态展示：点击格子会定位光标，键盘输入、退格、粘贴和选择行为复用 Liora `Input` 编辑管线。

## 可输入验证码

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
