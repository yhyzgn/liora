# Kbd

`Kbd` 用于展示键盘快捷键或按键提示，例如命令面板、菜单项、帮助说明和空状态中的 `⌘K` / `Enter` / `Esc`。

按键文字导出为原生文字标签，不新增焦点或快捷键处理；`Kbd` 只展示提示，快捷键仍由应用注册，这不等于已完成真实屏幕阅读器验证

在循环或共享工厂中构造多个实例时，为每个实例指定不同且稳定的 `.id("shortcut-save")`

## 基础 keycap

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
