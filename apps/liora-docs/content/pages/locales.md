# Locales 国际化开发指南

Liora 的 Locales 系统用于应用壳、组件默认文案和业务 UI 的运行时国际化。它的设计目标是低耦合：语言资源放在外部 TOML 文件里，Rust 调用处使用类型化 key，翻译后端可以由应用完全替换。

Docs 顶部主题选项与“关于 / 更新”面板的标题、说明和动作直接使用既有类型化 key，在渲染时按当前语言解析。关闭确认的标题、说明、复选框和动作，以及主题与窗口边框切换提示（含模式名）也使用 Docs 自己的既有语言资源。语言切换不会重建主题控件或替换其选中值与回调；文档正文并不随之自动翻译。Gallery 继续使用自己的应用语言资源，两应用不共用业务翻译表。

## 适用场景

使用 Locales 能解决这些问题：

- 语言包独立于 Rust 源码，放在 `assets/locales/<locale>.toml`。
- 调用处写 `locales::section::key`，不写 `"section.key"` 这种硬编码字符串。
- 应用运行时可以通过 `apply_locale(window, cx, locale)` 自由切换语言。
- 缺失 key 会 fallback 到配置的 fallback locale、Liora 内置核心资源，最后返回 key 本身。
- 如果应用已有翻译系统，可以实现 `Translator` 完全替换 Liora 默认查询逻辑。

## 目录结构

推荐每个应用 crate 自己维护语言资源：

```text
my-app/
├── Cargo.toml
├── build.rs
├── assets/
│   └── locales/
│       ├── en-US.toml
│       └── zh-CN.toml
└── src/
    └── main.rs
```

语言文件示例：

```toml
# assets/locales/zh-CN.toml
[common]
ok = "确定"
cancel = "取消"
loading = "加载中"

[docs]
title = "Liora Docs"
subtitle = "原生 GPUI 文档"

[empty]
description = "暂无数据"
```

```toml
# assets/locales/en-US.toml
[common]
ok = "OK"
cancel = "Cancel"
loading = "Loading"

[docs]
title = "Liora Docs"
subtitle = "Native GPUI documentation"

[empty]
description = "No data"
```

TOML 表会在运行时展平成点分隔路径，例如 `[docs] subtitle = "..."` 对应内部 key `docs.subtitle`。Rust 调用处不需要写这个字符串，而是使用生成的 `locales::docs::subtitle`。

## 生成类型化 key

为了让你可以使用 `locales::section::key` 这种强类型常量，Liora 提供了一个自动扫描 TOML 并生成 Rust 常量的代码生成模块（Codegen）。由于这是一个 build 阶段的工具且为了极简化依赖，它以源文件（`locales_codegen.rs`）的形式随 `liora-core` 源码发布，免去了单独引入一个构建依赖包的麻烦。

### 方案 A：在 Liora 根 Workspace 内的应用
如果你是在 Liora Monorepo 仓库内开发（如 Gallery 或 Docs），可以通过相对路径直接引用 `liora-core` 内部的生成器脚本。

1. 在 `Cargo.toml` 中添加 `toml` 作为构建依赖（编译期用于解析 locales 的 TOML 资源）：
```toml
[build-dependencies]
toml.workspace = true
```

2. 在你的应用 `build.rs` 中引入该生成器：
```rust
#[path = "../../crates/liora-core/src/locales_codegen.rs"]
mod locales_codegen;

fn main() {
    locales_codegen::generate_locales_from_package("liora_core::Locales");
}
```

### 方案 B：在外部独立应用中使用 Liora
如果你是从 crates.io 引入 `liora` 开发独立的外部应用，你可以通过以下步骤集成翻译生成器：

1. 在你的项目根目录下创建一个 `build-support` 目录，并从 Liora 的 [GitHub 仓库](https://github.com/yhyzgn/liora/blob/main/crates/liora-core/src/locales_codegen.rs) 中下载 `locales_codegen.rs` 并保存。
2. 在你的 `Cargo.toml` 中增加 `toml` 库作为构建依赖：
```toml
[build-dependencies]
toml = "0.8"
```
3. 在你的 `build.rs` 中引入你本地保存的脚本：
```rust
#[path = "build-support/locales_codegen.rs"]
mod locales_codegen;

fn main() {
    locales_codegen::generate_locales_from_package("liora::Locales");
}
```

### 在应用代码中包含生成的常量
无论使用上述哪种方案，在你的 Rust 应用源码（如 `main.rs` 或 `lib.rs`）中，只需一行代码即可将编译期生成的常量挂载进你的模块树中：

```rust
pub mod locales {
    include!(concat!(env!("OUT_DIR"), "/locales_keys.rs"));
}
```

默认情况下，生成器会自动扫描当前 package 根目录下的 `./assets/locales` 中的所有 `.toml` 语言包。当你新增或删除 TOML 里的 key 后，重新运行 `cargo check` 或 `cargo run`，Cargo 构建系统都会实时刷新 `locales::section::key` 的常量定义。

## 自定义扫描目录

如果语言资源不在默认目录，可以在当前 package 的 `Cargo.toml` 配置：

```toml
[package.metadata.liora.locales]
paths = ["assets/locales", "../shared/locales"]
```

路径可以是绝对路径，也可以是相对当前 package root 的路径。不要把 Gallery 或 Docs 的路径硬编码到 `liora-core`；应用应该由自己的 package 配置决定扫描范围。

## 初始化时加载语言资源

```rust
use liora::{Options, init_liora_with_options};

fn setup(cx: &mut gpui::App) {
    let options = Options::system()
        .with_locale("zh-CN")
        .with_fallback_locale("en-US")
        .try_with_locales_dir("assets/locales")
        .unwrap_or_else(|_| Options::system().with_locale("zh-CN"));

    init_liora_with_options(cx, options);
}
```

实际应用打包后，当前工作目录可能不是 crate 根目录。Gallery 和 Docs 使用绝对路径 helper：

```rust
fn app_locales_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/locales")
}
```

然后初始化时调用：

```rust
let options = Options::system()
    .with_locale("zh-CN")
    .with_fallback_locale("en-US")
    .try_with_locales_dir(app_locales_dir())
    .unwrap_or_else(|_| Options::system().with_locale("zh-CN"));
```

## 裸可执行程序的嵌入兜底

安装包和 portable archive 可以携带外部 `assets/locales/*.toml`，但 GitHub Release 里单独上传的裸 `exe` / binary 可能没有任何相邻资源目录。为了避免这种单文件运行场景显示 `language.label`、`language.zh_cn` 这类 key，推荐给应用内置一份基础语言包，然后再允许外部资源覆盖：

```rust
use liora::{LocalesMap, Options, parse_toml_translations};

fn embedded_locales() -> LocalesMap {
    LocalesMap::builtin()
        .override_locale(
            "en-US",
            parse_toml_translations(include_str!("../assets/locales/en-US.toml"))
                .expect("embedded en-US locale must parse"),
        )
        .override_locale(
            "zh-CN",
            parse_toml_translations(include_str!("../assets/locales/zh-CN.toml"))
                .expect("embedded zh-CN locale must parse"),
        )
}

fn app_options() -> Options {
    let options = Options::system()
        .with_locale("zh-CN")
        .with_fallback_locale("en-US")
        .with_locales_resources(embedded_locales());

    options
        .clone()
        .try_with_locales_dir(app_locales_dir())
        .unwrap_or(options)
}
```

查询顺序仍然尊重应用配置：外部目录加载成功时可以覆盖嵌入资源；外部目录缺失时，裸可执行程序会使用嵌入语言包。Gallery 和 Docs 已采用这套策略。

目录加载是原子的：`LocalesMap::load_dir` 先读取并解析整个目录，全部成功后才提交翻译；任意文件读取或 TOML 解析失败都保留原有资源。运行时 `load_locales_dir(cx, dir)` 失败时也保留原版本号与资源目录，宿主应显示错误，修复文件后再重试。成功加载仍按语言整体替换对应资源，不是逐 key 合并；目录中未出现的语言不受影响。Gallery/Docs 的上述初始化路径共用这一加载器，启动兜底策略不变。

`load_locale_file`（`LocalesMap` 方法和同名全局 helper）同样整体替换该语言；重载时删掉的 key 不会保留上次外部覆盖值，查询会继续按现有 fallback 链解析。`insert_locale` 与 `with_locale` 也保持整体替换；需要主动逐 key 覆盖时使用已有的 `override_locale`。

## 在组件里直接使用 key

很多 Liora 文本类组件支持 `LocalizedText`，可以直接传类型化 key。组件会在 render 阶段解析当前语言，因此运行时切换语言并刷新窗口后会自动显示新语言。

```rust
use liora::components::{Button, Empty, Paragraph, SegmentedOption, Text, Title};

fn content() -> impl gpui::IntoElement {
    gpui::div()
        .child(Title::new(locales::docs::title).h2())
        .child(Text::new(locales::docs::subtitle))
        .child(Paragraph::with_text(locales::empty::description))
        .child(Button::new(locales::common::ok).primary())
        .child(Empty::new().description(locales::empty::description))
}

fn language_options() -> Vec<SegmentedOption> {
    vec![
        SegmentedOption::new(locales::language::zh_cn, "zh-CN"),
        SegmentedOption::new(locales::language::en_us, "en-US"),
    ]
}
```

适合直接传 key 的常见位置包括：`Button::new(...)`、`Text::new(...)`、`Title::new(...)`、`Paragraph::with_text(...)`、`Tag::new(...)`、`Label::new(...)`、`Menu::new(...)`、`MenuItem::new(...)`、`SegmentedOption::new(...)`、`Checkbox::label(...)`、`Input::placeholder(...)`、`Empty::description(...)`、`MessageBox::new(...)`。

`MessageBox::new(title, content)` 接收 key 时，标题只在打开时解析；切换语言后需要重新打开才能更新标题。正文和按钮文字则会在刷新窗口后使用当前语言。

## 什么时候使用 `tr(cx, key)`

有些 API 需要立即拿到 `SharedString` 或 `String`，这时使用 `tr(cx, key)`：

```rust
use liora::{locales, tr};

fn window_title(cx: &gpui::App) -> gpui::SharedString {
    tr(cx, locales::docs::title)
}

fn template(cx: &gpui::App, version: &str) -> String {
    tr(cx, locales::update_status::available)
        .to_string()
        .replace("{version}", version)
}
```

经验规则：组件构造器能接收 key 时直接写 `locales::...`；需要立即字符串、拼接模板、toast、窗口标题或第三方 API 文本时用 `tr(cx, locales::...)`。

## 运行时切换语言

使用 `apply_locale` 切换当前语言并刷新当前窗口：

```rust
use liora::apply_locale;

fn switch_to_english(window: &mut gpui::Window, cx: &mut gpui::App) {
    if let Err(error) = apply_locale(window, cx, "en-US") {
        eprintln!("failed to switch locale: {error}");
    }
}
```

如果目标语言文件尚未加载，可以使用 `switch_locale_from_dir(window, cx, locale, dir)`。它会先从目录加载 `<locale>.toml`，再切换并刷新窗口。

切换语言时需要注意避免 GPUI entity 重入更新：不要在某个控件自己的 update 闭包里同步 update 同一个控件。Gallery/Docs 的做法是先更新全局 locale，再刷新需要重建 label/options 的实体，必要时通过 `window.defer(...)` 延后。

Gallery 的侧栏导航会在语言切换后重建已解析的 About 标签、搜索索引和菜单项，立即更新分类标题与无匹配提示；保留当前搜索内容、活动页面和原有菜单实体，不需要重新输入搜索或重开窗口。

Docs 的侧栏搜索框直接保存类型化 `locales::docs::search_placeholder`，在渲染时解析当前语言；切换语言会更新占位提示及默认可访问名称，保留原有 Input 实体和搜索内容，不需要重建输入框。

## Fallback 行为

查询顺序如下：

1. 应用自定义 `Translator`。
2. 当前 locale 的 TOML 资源。
3. fallback locale 的 TOML 资源。
4. Liora 内置核心 fallback TOML。
5. key 路径本身。

这意味着缺失 key 不会 panic，但会显示类似 `docs.subtitle` 的路径，方便你发现漏翻译。

内置核心兜底使用英文资源，首次使用时解析一次，后续直接查询缓存。`LocalesMap::builtin()` 返回独立可修改的资源表；覆盖其中一份不会改变其他资源表或最终内置兜底。此优化减少 CPU 侧重复解析，不代表界面帧延迟改善。

## 自定义 Translator

应用可以完全替换翻译系统：

```rust
use gpui::SharedString;
use liora::{LocaleId, Options, Translator, init_liora_with_options};

struct AppTranslator;

impl Translator for AppTranslator {
    fn translate(&self, locale: &LocaleId, key: &str) -> Option<SharedString> {
        Some(format!("{}:{}", locale.as_str(), key).into())
    }

    fn has_locale(&self, locale: &LocaleId) -> bool {
        matches!(locale.as_str(), "zh-CN" | "en-US")
    }
}

fn setup(cx: &mut gpui::App) {
    init_liora_with_options(
        cx,
        Options::system()
            .with_locale("zh-CN")
            .with_translator(AppTranslator),
    );
}
```

运行时也可以使用 `set_translator(cx, translator)`、`set_shared_translator(cx, translator)` 或 `clear_translator(cx)` 替换/清除 translator。

## 宏定义轻量 key 模块

如果你不想使用外部 TOML 生成器，也可以用宏定义少量 key：

```rust
liora::locales! {
    pub mod app_locales {
        docs { title, subtitle }
        dashboard { refresh, empty_state }
    }
}

fn subtitle(cx: &gpui::App) -> gpui::SharedString {
    liora::tr(cx, app_locales::docs::subtitle)
}
```

宏适合小范围手写 key。正式应用建议优先使用外部 TOML + `crates/liora-core/src/locales_codegen.rs`，因为它能从真实语言资源生成 key，并随 TOML 变更自动更新。

## 开发检查清单

- 新增 UI 文案时，先写到对应 `assets/locales/*.toml`。
- 运行 `cargo check` 让 build script 生成新的 `locales::section::key`。
- 调用处优先传 `locales::section::key`，不要写 `"section.key"`。
- 需要立即字符串时才使用 `tr(cx, key)`。
- Gallery/Docs 应用壳文案要双语；Docs markdown 正文不需要拆成双语文件，除非产品明确要求。
- 如果看到界面显示 `section.key`，说明当前 locale 和 fallback locale 都缺少该翻译。
