# Liora 会话交接 · 2026-12-31

从 [AGENTS.md](../AGENTS.md) 和共享索引进入。接手时重新核对 `git status -sb`、`git worktree list` 和 `gh issue list --state open`。

## 当前目标

继续[控件重设计](plans/001_liora_macos_controls.md)和[样板与 GitHub 问题](tasks/002_controls_baseline.md)。138 个模块以轻量、简约、操作反馈明确为目标。避免厚阴影、重复描边和油亮渐变。Markdown、PDFReader 专项后置。先验证三组八个样板，再扩展。保留纯 Rust、固定 GPUI 和既有 API。

## 交付与验证

- 已核实 main 与 origin/main 同步到 99832734。#7、#14、#4、#15 已完成并回读，提交分别为 dc99f3b7、5592be58、3afb35eb、bbd4c31a。#5 的 e568bccf 新增安全的 on_submit，旧 on_enter 传出可变实例，仍不可重借同一实体，保留开放状态。
- #8 字体缓存 fd883a50 已推送并回读 Completed。#9 字体继承 62a539b7 已推送并回读 Completed。#12 静态 label 99832734 已推送并回读 Completed。#10 修复窗口坐标和自动消息，已验证原生主题切换及到期消失。详见[验证记录](tasks/002_controls_baseline.md)。后续以远端提交和工单回读为准。
- 每项遵循[工程规范](system/conventions.md)。英文注释，多行文档注释。每个小任务编译、测试并运行实操，核对具体变化后独立提交、推送、核验远端。仅在全部诉求通过后以 Completed 关单并回读，逐项汇报。遇阻最多连续尝试三次再复盘。

## 下一步与未交付改动

三个独立工作树 target/issue-14、target/issue-4、target/issue-15 均基于 b6ad17a4，保有本机差异。相关功能已在主分支交付，不重复集成，不清理这些工作树。

下一项为 #13，消除 GPUI Web 对 unicode-properties 的精确锁。#5 保持旧接口兼容。#6、#11、#13 需分别验证 GPUI 源提交与实际消费修订。Wayland 多屏、macOS、Windows 真机、三组样板和 release 性能对照尚未验收。
