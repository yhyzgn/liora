# Upload

上传入口与文件列表组件，负责展示选择文件、进度、状态、数量限制和禁用态。真实上传流程由业务层接入，组件保持 GPUI 原生交互。

## 基础文件列表

展示普通上传按钮、文件状态和进度。可使用 `accept`、`max_size` 与 `tip` 告知用户约束。

### 效果

::Demo{component="UploadBasic"}::

### 代码

```rust src="upload/basic.rs"
```

## 文件拖放与重试

开启 `drag(true)` 后可从文件管理器拖入本地文件，也可以点击或按 Enter、空格打开系统选择器。两种入口共用类型、大小、数量和多选限制。目录、无法读取元数据的路径和重复路径会被跳过。每批至少添加一个文件才调用一次 `on_select`，取消选择或全部拒绝时不会调用。

注册 `on_retry` 后，失败项会出现重试按钮。示例只在本地模拟进度。真实传输由宿主管理，使用 `set_file_state` 按 ID 更新状态、进度和说明。移除时可在 `on_remove` 中取消任务。更新已移除的 ID 会返回 `false`，重新添加同一路径时请由宿主区分新旧任务。

### 效果

::Demo{component="UploadDrag"}::

### 代码

```rust src="upload/drag.rs"
```

## 图片卡片

`picture_card` 适合图片、封面、素材等视觉文件列表，能同时呈现成功和上传中状态。

### 效果

::Demo{component="UploadPictureCard"}::

### 代码

```rust src="upload/picture_card.rs"
```

## 数量限制与禁用

`limit` 达到上限后入口自动禁用；`disabled(true)` 可禁用整个上传控件。

### 效果

::Demo{component="UploadLimits"}::

### 代码

```rust src="upload/limits.rs"
```
