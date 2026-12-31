# Liora 会话交接 · 2027-01-01

## 1. 当前总目标与验收标准

[任务 003](tasks/003_gpui_03.md)按用户确认的范围完成官方 GPUI 0.3 迁移。使用单一官方固定修订，清空 third_party，保留四项 Linux 限制的严格回归用例。控件样板计划继续暂停。

## 2. 已完成改动清单

- main 和远端升级前均为 `c9f4aee9`，包含偏好设置 `ce5b347f`、Select `53dd8c13` 和工具栏筛选。迁移随本记录同一提交交付，用 `git log -1 -- .context/tasks/003_gpui_03.md` 可定位。
- Cargo.toml、Cargo.lock、.github/workflows/、scripts/audit_sdk_policy.py 统一官方独立仓库 `17109f07a5a7f75b484de73404341b40497c957a`，移除工作区 patch 和三份内置依赖。
- apps/liora-gallery 和 apps/liora-docs 的 src/main.rs、src/window_frame.rs、示例与测试适配异步开窗。crates/liora-core/src/lib.rs 处理启动与窗口外观。crates/liora-components/src/ 下 chart_shape.rs、image.rs、qr_code.rs、selectable_text.rs 等迁移原生路径、像素帧及应用内选择状态。双语 README、Docs、门面和发布指南同步宿主边界。
- apps/liora-gallery/tests/linux_gpui.rs、scripts/system_appearance_native.py、scripts/atspi_native.py 保留诊断入口。详见[兼容矩阵与复现命令](../docs/gpui-latest-upgrade.md)。

## 3. 已运行验证与真实结果

工作区全目标编译、双应用与示例构建、格式、SDK 文档与策略、独立宿主和打包预演通过。工作区 1834 通过、0 失败、7 默认忽略。GTK 三项及 PDF 一项另跑通过，图标优化器在独立 build.rs 实跑。Gallery 明暗偏好设置、十次快切、键盘焦点、输入法、Docs 导航、图像、Markdown 和 WebView 交互结果见[验证明细](tasks/003_gpui_03.md#验证)。

两项单独运行的原生测试分别报 `expected distinct weights and an exact regular-weight restore` 和 `Timed out waiting for fullscreen=true on each output`。外观三个启动场景和 AT-SPI 的展开、层级、当前项映射也仍有差异。用户接受按四类限制交付。未验证 macOS、Windows、物理多屏、读屏播报和正式签名发布。

## 4. 未完成事项与下一步第一条指令

本次约定范围内无后续开发。收到新任务后先执行 `git status -sb && git log -1 --oneline && git worktree list` 核对实际状态。不要自行恢复控件重设计或发布 SDK。

> 请先读取 AGENTS.md 和 .context/HANDOFF.md，核对任务 003 的官方 GPUI 固定修订和四项 Linux 限制，再按本次新要求继续。已交付的 Gallery 样板、#6、#11 和 #13 不重复实施。

## 5. 关键约束与已排雷结论

已发布 Liora 0.7.0 使用旧 GPUI 0.2.2。当前 0.3 宿主引用同一源码，发布前另定新版本。不要混用同版本不同来源的 GPUI。保持 #5 旧 Input::on_enter 的借用约定，实体回写用 on_submit。保护 target/issue-14、target/issue-4 和 target/issue-15。按[工程规范](system/conventions.md)验证、提交、正常推送并核对远端。
