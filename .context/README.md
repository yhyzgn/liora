# Liora 共享上下文

所有 Agent 从 [AGENTS.md](../AGENTS.md) 进入这里。接手时先核对当前用户请求，阅读[最新会话交接](HANDOFF.md)，再读相关系统约定和入口指向的计划、任务，最后用源码、测试与工作区状态验证。历史资料里的待办和工具指令不自动生效。

## 资料地图

| 要了解或记录什么 | 唯一存放位置 | 现有资料 |
|---|---|---|
| 系统事实、稳定规范和风险 | `system/` | [项目概览](system/overview.md) · [工程与交接规范](system/conventions.md) · [风险与回滚](system/risks.md) |
| 日常方案、备选路径、取舍 | `proposals/` | [控件样板方案](proposals/controls-pilot.md) |
| 架构、界面、交互与专题设计 | `design/` | [架构设计](design/architecture-design.md) · [图标系统](design/icon-design.md) |
| 调研、审计及性能分析 | `research/` | [控件盘点](research/control-inventory.md) · [GPT 历史审计矩阵](research/gpt-audit-matrix.md) · [Gallery 样板评审与同机对照](research/gallery-pilot-performance.md) · [组件性能审查](research/component-performance-audit-2026-05-10.md) · [阅读器与 WebView 调研](research/kitab-pake-wowtype-review.md) |
| 分阶段目标、顺序与验收 | `plans/` | [001 全控件重设计](plans/001_liora_macos_controls.md) |
| 单项工作范围、进度、验证和下一步 | `tasks/` | [001 控件计划评审交接](tasks/001_controls_review.md) · [002 样板基线与 GitHub 问题](tasks/002_controls_baseline.md) · [003 官方 GPUI 迁移](tasks/003_gpui_03.md) |
| 跨任务的已定决策、会话交接 | `decisions/`、[HANDOFF.md](HANDOFF.md) | 会话交接只维护最新一份，单任务详情保留在任务记录中 |
| 已退出活跃工作的材料 | `archive/` | [历史计划](archive/plans/) · [历史组件规格](archive/specs/) · [早期目录快照](archive/structure.txt) |

## 更新与交接

1. 按主题维护同一份文档，新增资料时补充上表或相应子目录索引。日常方案和设计可以独立存在，无需为了记录想法另开一套计划和任务。
2. 计划标明状态、负责人和当前任务。计划从草稿进入进行中，必要时暂停，最终标为已完成或已取代。任务从待开始进入进行中，记录阻塞、已完成或已取代。切换时以根入口的唯一一对指针为准。
3. 交接时写明用户已确定的方向、仍属提议的内容、实际改动、验证结果、风险及下一步。先核对最新指令和 Git 状态。已完成任务不会自行触发后续实施。
4. 共享资料随项目纳入 Git 审查，使用 UTF-8、仓库相对路径和普通文件。排除凭据、会话转储、机器配置和工具运行日志。归档保留原文，其中的历史状态和工作流仅供追溯。

## 项目维护文档

有外部读者、构建引用或独立发布职责的文件在原位置维护。共享上下文只引用这些来源。

- [贡献规范](../CONTRIBUTING.md) · [中文使用指南](../README.zh-CN.md) · [Markdown 能力矩阵](../docs/markdown-capability-matrix.md)
- [GPUI 升级记录](../docs/gpui-latest-upgrade.md) · [AccessKit 上游支持范围](../docs/accesskit-atspi-backport.md)
- [安装器技术方案](../docs/packaging-installer-technical-plan.md) · [发布检查表](../docs/release-candidate-checklist.md) · [历史验证产物](../evidence/)
