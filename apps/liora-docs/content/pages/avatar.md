# Avatar

`Avatar` 用于以图标、图片或字符展示用户和对象。

## 形状

### 效果

::Demo{component="AvatarShapes"}::

### 代码

```rust src="avatar/shapes.rs"
```

## 尺寸

### 效果

::Demo{component="AvatarSizes"}::

### 代码

```rust src="avatar/sizes.rs"
```

## 展示类型

使用 `.embedded(bytes)` 加载随应用发布的图片，或用 `.src(url)` 配置远程图片。图片无法解码时可通过 `.alt(...)` 显示备用文字。未设置图片和图标时也可直接使用备用文字。一至两个字符会完整显示，更长的姓名只显示首个完整字符，保留组合重音与连写表情。

### 效果

::Demo{component="AvatarContent"}::

### 代码

```rust src="avatar/content.rs"
```
