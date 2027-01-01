# Kbd

`Kbd` 用于展示键盘快捷键或按键提示，例如命令面板、菜单项、帮助说明和空状态中的 `⌘K` / `Enter` / `Esc`。

按键文字导出为原生文字标签，不新增焦点或快捷键处理；`Kbd` 只展示提示，快捷键仍由应用注册，这不等于已完成真实屏幕阅读器验证

在循环或共享工厂中构造多个实例时，为每个实例指定不同且稳定的 `.id("shortcut-save")`

## 平台组合键

`Kbd::new` 原样显示传入的文字。使用 `Keystroke::parse_with_os` 解析应用的按键绑定，再用 `Kbd::from_keystroke` 生成相应平台的键帽。例如 `secondary-k` 在 macOS 显示为 `⌘K`，在 Linux 和 Windows 显示为 `ctrl-K`。

固定绑定只需格式化一次。下面的示例在窗口中保存键帽，重绘时复用它们。应用允许改键时，在绑定更新后重新生成对应的键帽。长组合键在空间不足时会折行。

### 效果

::Demo{component="KbdBasic"}::

### 代码

```rust src="kbd/basic.rs"
```

## 尺寸

### 效果

::Demo{component="KbdSizes"}::

### 代码

```rust src="kbd/sizes.rs"
```

## 组合行

### 效果

::Demo{component="KbdComposition"}::

### 代码

```rust src="kbd/composition.rs"
```
