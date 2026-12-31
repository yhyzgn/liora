# 项目概览

Liora 是 Rust 2024 原生桌面 UI SDK。[工作区清单](../../Cargo.toml) 声明 19 个成员，默认成员为 Gallery，GPUI 和平台层共用固定的 Git 修订。[工具链](../../rust-toolchain.toml) 固定为 1.100.1。依赖版本以清单和锁文件为准。

## 代码入口

- [统一 SDK](../../crates/liora/src/lib.rs) 导出组件、运行时、主题、图标和托盘。[可选功能](../../crates/liora/Cargo.toml) 包括打包和更新。网页嵌入由下游显式依赖 [独立 WebView](../../crates/liora-webview/README.md)。
- [Gallery](../../apps/liora-gallery/src/main.rs) 和 [Docs](../../apps/liora-docs/src/main.rs) 调用 [组件初始化](../../crates/liora-components/src/lib.rs) 的 `init_liora_with_options`，依次初始化 [核心配置](../../crates/liora-core/src/lib.rs)、消息、按键绑定与窗口键盘导航。状态由宿主持有的 GPUI 实体保留。
- 本地分别运行 `cargo run -p liora-gallery` 和 `cargo run -p liora-docs`。原生依赖与显示环境参见 [环境要求](../../README.zh-CN.md)。托盘、更新、打包与发布按各自宿主及平台边界核验。

## 验证入口

[AGENTS.md](../../AGENTS.md) 列出检查和打包命令。[CI](../../.github/workflows/ci.yml) 覆盖格式、工作区编译与测试、文档片段和打包演练。具体交互用例见 [组件测试](../../crates/liora-components/tests/) 和模块内测试。[原生启动检查](../../.github/workflows/runtime-verify.yml) 无法单独证明交互、性能或无障碍达标。这里未测量代码覆盖率。
