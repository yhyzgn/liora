# Liora 会话交接 · 2026-12-31

## 1. 当前总目标与验收标准

从 [AGENTS.md](../AGENTS.md) 和[共享索引](README.md)进入[控件重设计](plans/001_liora_macos_controls.md)与[任务 002](tasks/002_controls_baseline.md)。先修复影响样板的 GitHub 问题，验证三组八个控件的交互、明暗与性能，再扩展至其余模块。Markdown、PDFReader 专项后置。

## 2. 已完成改动清单

- main 在交接起点已与 origin/main 同步至 `c9388106`。#7、#14、#4、#15、#8、#9、#12、#10 已关闭，逐项证据见任务 002。#5 的 `e568bccf` 提供安全的 on_submit，旧 on_enter 仍传出可变实例。
- #13 的 `d777a29e` 放宽 `third_party/gpui/crates/gpui_web/Cargo.toml` 的精确锁。消费端更新根清单与锁、SDK 策略与测试、双语 README、门面、Docs、AccessKit 示例和 CI。根目录 HANDOFF.md 链接到本文件。接手时用 git log 和 GitHub 状态核实消费端交付。

## 3. 已运行验证与真实结果

#13 旧修订复现精确版本冲突，独立宿主使用新 Git 修订和 0.1.5 构建运行通过。Linux 普通依赖树无 gpui_web。SDK 策略及 11 项测试、工作区全目标检查、定向测试 290 项及 2 项托盘补测、原生外观切换与两个应用导航通过。未覆盖浏览器或其他系统。

## 4. 未完成事项与下一步第一条指令

1. 执行 `git status -sb`、`git worktree list`、`gh issue list --state open`，核对 #13 消费端提交和关闭状态。
2. 接续 #6，复现 Linux 中文可变字体 100、400、700 三档字重，验证实际字形与回退路径。#11 需 Wayland 多屏、无指定及热拔插验证。
3. 保留 #5 旧接口兼容，随后推进三个组合样板。macOS、Windows、release 性能对比尚待验证。

> 请先读取 AGENTS.md 和 .context/HANDOFF.md，核对 #13 交付后继续 #6，验收 Linux 中文可变字体在 100、400、700 下的实际字形，并分别验证 GPUI 源和固定修订的消费路径。

## 5. 关键约束与已排雷结论

遵循[工程规范](system/conventions.md)。GPUI 源先验证推送，再独立固定消费修订。锁文件可含跨目标 Web 依赖，检查桌面构建时以普通依赖树为准。保留 target/issue-14、target/issue-4、target/issue-15 三个独立工作树的本机改动。每项独立验证、提交、推送与核对，全部诉求通过后再以 Completed 关闭。
