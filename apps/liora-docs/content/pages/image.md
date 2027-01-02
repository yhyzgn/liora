# Image

`Image` 用于渲染远程或本地图片，支持填充模式、圆角/圆形、阴影、占位、失败态以及预览能力。

## 基础用法

远程图片用于验证网络加载效果，本地图片适合稳定的文档和业务资源。

本页通过 `include_bytes!` 将 Docs 自带的 `app-icons/liora-docs.png` 嵌入二进制。示例中的 `local` 是传给 `Image::embedded` 的静态图片字节。若图片位于运行时文件系统中，请将文件路径传给 `Image::local`。

运行时文件和远程图片通过 GPUI 在后台加载，加载时显示 `placeholder`，失败时显示 `fallback`。相同来源的 Image 和 Preview 共用结果，最后一个使用者卸载后释放。重新挂载会重新读取文件，加载完成前无法打开预览。

内嵌字节首次同步解码。按静态字节的地址和长度复用结果，缓存按写入顺序淘汰，最多 128 项和 64 MiB 解码像素。单张超出上限时照常显示但不缓存。该限制不包含正在显示的图片、加载任务与 GPUI 纹理图集。

### 效果

::Demo{component="ImageBasic"}::

### 代码

```rust src="image/basic.rs"
```

## 填充方式

使用 `ImageFit` 控制图片在固定容器中的裁剪和缩放策略。

### 效果

::Demo{component="ImageFit"}::

### 代码

```rust src="image/fit.rs"
```

## 形状与状态

图片可以设置圆形裁剪、圆角边界、ring sleeve、阴影、空状态和失败态。

远程图片加载期间显示 `placeholder`，读取或解码失败后显示 `fallback`。下方用无法连接的回环地址演示失败态。`Image::empty()` 没有图片来源，可以用 `fallback` 自定义空态。

### 效果

::Demo{component="ImageStates"}::

### 代码

```rust src="image/states.rs"
```

## 点击预览

启用 `preview(true)` 后，点击图片会打开原生预览层。

### 效果

::Demo{component="ImagePreview"}::

### 代码

```rust src="image/preview.rs"
```
