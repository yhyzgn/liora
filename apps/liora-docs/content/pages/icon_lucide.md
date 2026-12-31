# Lucide Icons

Lucide 图标库通过 `liora::icons_lucide::IconName` 暴露强类型 `IconName`。本页只展示 Lucide 的完整图标清单；点击任意正方形图标 item 即可复制可直接粘贴到代码中的完整 Rust 路径。

## 用法

```rust
use liora_icons::Icon;
use liora::icons_lucide::IconName;

let icon = Icon::new(IconName::Settings).size_lg();
```

## 单文件分发

在应用的 `Cargo.toml` 中为同一版本和来源的 Lucide 依赖开启 `embed-common`。

```toml
liora-icons-lucide = { path = "../liora/crates/liora-icons-lucide", features = ["embed-common"] }
```

应用继续使用 `liora_icons::IconAssetSource`，或让自定义资源加载器转交图标请求。`Settings`、`Search`、`Check`、`X` 等常用图标直接内嵌，无需随程序复制 SVG 或保留 Cargo 缓存。其余图标仍需打包资源。默认关闭该特性。

## 完整 IconName 清单

::Demo{component="IconCatalogLucide"}::
