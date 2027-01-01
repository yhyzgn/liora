# Message

`Message` 是 Liora 的全局提示层，适合用来展示操作反馈、成功提示、告警和错误。

先调用 `liora::init_liora(cx)`，再在窗口根节点末尾挂载一个 `liora_components::PortalLayer`。使用 Shell 时可直接写 `Shell::new(content).overlay(PortalLayer)`。消息自动显示在窗口上方居中位置，图标和文字按实际背景色选择黑色或白色。旧代码仍可调用 `message::render_messages(cx)`，同一队列中的消息只挂载一次。

每条消息从加入时起独立计时，默认 3 秒后自动移除；新消息不会重置旧消息的到期时间。与 Notification 不同，Message 不会因悬停而暂停，也没有关闭按钮。

每条可见提示向原生辅助功能树显式导出 `Status` 角色、提示正文名称和 `Live::Polite` 属性；不会抢走焦点或新增 Tab 停靠点。消息移除时，对应状态也会消失。是否实际播报取决于平台与读屏软件，不能仅凭这些属性保证。

如果通知和短提示同时显示，宽窗中短提示仍在顶部居中，文字会在通知栏之前换行。空间不足时，短提示改在窗口下方居中，右上角通知的关闭位置保持不变。

## 快捷宏

下面是四种最常用的 toast 宏，它们都会复用同一个全局 Message 层。

点击 **Stack messages** 会一次加入三条独立消息。也可以间隔点击其他按钮，观察每条消息按各自的 3 秒期限移除。

点击 **Clear messages** 调用 `MessageManager::clear(cx)`，同时清空本应用所有窗口中的短提示，取消对应的过期任务。此前已调用但尚未显示的 toast 宏也会失效。之后提交的消息仍会显示完整的 3 秒。这不会关闭 Notification 或改变键盘焦点。

### 效果

::Demo{component="MessageTypes"}::

### 代码

```rust src="message/types.rs"
```

## 模板格式化

下面的两个按钮分别使用 `format!` 风格的位置参数和命名参数。

### 效果

::Demo{component="MessageFormatting"}::

### 代码

```rust src="message/formatting.rs"
```

## 交互演示

Gallery 和 Docs 都直接执行上述 `.rs` snippet 中的 `message_types()` 与 `message_formatting()` 工厂，展示同一套真实按钮和回调；页面展示的代码就是两处演示共用的可执行源码。这两个 snippet 也由现有 `check_snippets` 编译检查入口导入。
