# Liora 会话交接 · 2026-12-31

## 1. 当前总目标与验收标准

从 [AGENTS.md](../AGENTS.md) 和[共享索引](README.md)进入[控件重设计](plans/001_liora_macos_controls.md)与[任务 002](tasks/002_controls_baseline.md)。先解决样板相关 GitHub 问题，再验证三组八个控件的交互、明暗与性能。Markdown、PDFReader 专项后置。

## 2. 已完成改动清单

- main 的 #7、#14、#4、#15、#8、#9、#12、#10、#13 已关闭。#13 消费提交为 `76758dc9`。#5 的 `e568bccf` 提供安全的 on_submit，旧 on_enter 仍传出可变实例。
- #6 源修订 `ee727e0d` 已推送，GPUI 排版、回退与 WGPU 光栅化传递字重。消费端更新 Cargo.toml、Cargo.lock、SDK 策略与测试、双语 README、门面、Docs 和 AccessKit 示例。以 Git 与 GitHub 回读核对消费端交付。

## 3. 已运行验证与真实结果

#6 在 Linux 独立宿主以固定 Git 修订及 FontConfig::system() 验证。Xvfb 实点三次，直接、回退及默认中文三行均区分 100、400、700，切回 400 后逐像素恢复。KWin 虚拟 Wayland 配合软件 Vulkan 派发点击并核对字形遮罩。SDK 策略、工作区全目标、Gallery 与 Docs 导航通过。未覆盖物理多屏、其他系统或性能测量。

## 4. 未完成事项与下一步第一条指令

1. 执行 `git status -sb`、`git worktree list`、`gh issue list --state open`，核对 #6 消费端与关闭状态。
2. 接续 #11，复现 Wayland 全屏窗口忽略目标输出的问题，验证双屏、无指定、退出再进入及热拔插。
3. 保留 #5 旧接口兼容，随后推进三个组合样板。macOS、Windows、release 性能对比尚待验证。

> 请先读取 AGENTS.md 和 .context/HANDOFF.md，核对 #6 交付后继续 #11，验收 Wayland 指定副屏、无指定和移除输出后的全屏行为，分别验证 GPUI 源和固定修订消费路径。

## 5. 关键约束与已排雷结论

遵循[工程规范](system/conventions.md)。GPUI 源先验证推送，再独立固定消费修订。使用虚拟 KWin 和软件 Vulkan 时隔离显示环境。保留 target/issue-14、target/issue-4、target/issue-15 三个独立工作树的本机改动。每项独立验证、提交、推送与核对，全部诉求通过后再以 Completed 关闭。
