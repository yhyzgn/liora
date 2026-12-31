# Liora Repository Guide

## 强制读取

**所有 Agent 必须将项目上下文统一保存在仓库根目录 `.context/`，这是跨 Agent 交接的唯一目录。** 本文件是共用入口。每次接手先读 [.context/README.md](.context/README.md)，再按本次请求查阅相关规范、计划和任务，并核对源码及工作区。

## 不可违反的规则

- 计划、日常方案、设计、规范、调研、决策、任务进度、验证摘要和交接记录一律按内容写入 `.context/`。禁止按工具或 Agent 名拆分，即使工具模板默认另有路径也须改用这里。
- 禁止将 `.omx/`、`.codex/`、`.claude/`、`.gemini/` 等专属目录作为项目记忆、工作文档或交接来源。不得双写、镜像或依赖本机私有路径。工具自动产生的运行状态和日志不得进入共享上下文。

## xingchi 会话交接（强制）

- xingchi 渠道每个会话最多 **100 轮**。每轮开始及准备开展长任务前检查当前会话的累计对话轮次。接近 **75%** 时主动交接，最迟在第 **75 轮** 执行，无需等待用户提出。上下文压缩、重试或切换任务不能重置计数。
- 优先使用渠道报告的轮次。无法取得准确计数时，依据可核实的当前会话记录保守估算。若历史不完整且无法排除已接近阈值，立即提前交接并说明计数不确定。禁止用上下文占用率代替对话轮次。
- 先同步当前任务，再自动更新唯一的 [.context/HANDOFF.md](.context/HANDOFF.md)，写清目标与约束、分支和已推送提交、未提交改动、验证证据、阻塞、剩余工作及下一步。交接后有新进展时同步刷新。新会话接手时从共享索引进入，核对交接与实际工作区。
- 写好后立即在控制台明确提醒用户「请开新会话，读取 AGENTS.md 和 .context/HANDOFF.md 后继续」。若写入受阻，立即报告原因并在控制台给出可恢复的摘要和同一提醒。

## 开发强制规范

1. **英文注释**。所有新增或修改的代码必须配有有意义的英文注释，说明目的、约束、边界或设计取舍。所有文档注释必须为多行，至少两行有实际内容的英文说明。Rust 使用连续的 `///`、`//!` 或多行文档块，禁止单行文档注释。
2. **每个小任务独立验证和交付**。完成一项就编译受影响目标、运行相关测试并实际运行检查变更路径。GUI 允许无头运行，必须实操对应元素并核实结果，仅打开页面不算通过。全部通过后立即自动提交并推送到当前分支的上游，核对远端提交。不得合并数项后再验证。检查失败或未执行时不得提交或推送。
3. **同一难题最多连续尝试三次**。第三次失败后必须停止沿当前思路试错，自动退回一个或多个已验证的决策点，复盘根因、前提和替代方案。有新证据或实质不同的方案才可继续。保护用户改动和已交付历史。
4. **逐项在控制台汇报**。每完成一个任务或小任务，核实交付结果后立即在用户可见的控制台依次报告「完成了」「还剩」「下一项是」三项，再开始下一项。不得只写入文件或等到整批结束才汇报。最后一项也要明确报告「还剩 0 项」「下一项是无」。

具体执行方式和示例见 [工程与交接规范](.context/system/conventions.md)。

## 当前工作指针

- 当前计划：`.context/plans/001_liora_macos_controls.md`
- 当前任务：`.context/tasks/002_controls_baseline.md`

## 历史约束

Follow the current user's task and the verified repository state. Do not resume, reconstruct, or prioritize historical tasks unless the user explicitly asks.

## 项目摘要

Liora is a Rust 2024 Cargo workspace for native desktop UI built with GPUI. The reusable SDK is split into focused crates for core runtime services, theme tokens, components, icons, tray integration, packaging, updating, and optional WebView embedding. `apps/liora-gallery` and `apps/liora-docs` are the canonical native applications and dogfooding surfaces.

## 核心业务边界

- Keep SDK crates application-agnostic; application behavior belongs in Gallery, Docs, or the downstream host.
- Keep the default SDK, Gallery, Docs, and shared controls pure Rust with native GPUI. Do not add Tauri, HTML/CSS/DOM, browser runtime, or frontend build paths.
- `crates/liora-webview` is a separate, explicit opt-in WRY crate for downstream host-owned web content. It is not part of the facade, default SDK, Gallery, Docs, or other controls.
- Preserve the one-way dependency shape: applications consume SDK crates; reusable components may depend on core, theme, and icons, but SDK crates must not depend on application code.
- Stateful controls retain their GPUI entities and explicit event/state ownership. Keep overlays and global feedback in their established native layers.

## 技术和数据红线

- Use the official standalone zed-industries/gpui source and the immutable revision declared by the workspace `Cargo.toml`; do not introduce a second GPUI fork or a developer-local path into publishable manifests.
- Keep application platform features and root dependency patches explicit. A downstream host that uses GPUI types must use the same GPUI source and revision as the SDK.
- Use the registry AccessKit adapter selected by the lockfile. Keep the workspace free of dependency overrides and vendored GPUI copies.
- Keep public entry points thin, prefer existing component patterns, and avoid warning-suppression or lint-downgrade workarounds.
- Public behavior changes should update the relevant Gallery example, Docs page/snippet, and regression coverage when applicable.

## 生命周期与上下文传播

新建或迁移资料时更新共享索引。交接前将范围、决策、完成项、验证结果、未决问题和下一步写回对应文档。切换工作时同步更新上方指针及计划和任务的互链。引用项目文件用仓库相对路径，禁止存放凭据或原始会话转储。

## 安全验证

Run the smallest relevant focused check first, then the standard gates as needed:

```bash
cargo fmt --all --check
cargo check --workspace --all-targets
cargo test --workspace
cargo check -p liora-docs --bin check_snippets
cargo run -p xtask -- package validate
cargo run -p xtask -- package release-readiness
cargo run -p xtask -- package ci --all-apps --format platform-defaults --dry-run --skip-build
cargo run -p xtask -- package install-smoke --all-apps --format platform-defaults --dry-run
git diff --check
```

Select verification commands by the affected files and behavior; do not run unrelated workspace or application checks. Native runtime, accessibility, packaging installation, signing, notarization, and cross-platform checks require the relevant host or protected environment; compile/test success alone does not establish them.

## 外部基础设施限制

- Packaging and release behavior goes through `xtask package` and `liora-packager`.
- Before a tag release, use `docs/release-candidate-checklist.md`, verify the package version matches the `vX.Y.Z` tag, and run the local validation and dry-run gates.
- Publish native app artifacts only through `.github/workflows/package.yml`; publish SDK crates only through `.github/workflows/release-sdk.yml`.
- Keep signing keys, notarization credentials, registry tokens, and other release secrets in protected environments. Do not commit them or run real publication from an ordinary development checkout.

## 变更前记录

涉及跨任务的变更时，在对应任务中记录范围、主要风险、验证和回滚方法。

## 审查、提交和推送

Prefer small, reversible, reviewable diffs. Preserve user-owned work, staged changes, stashes, and other worktrees. Verify the exact files and commands relevant to a change before claiming completion; do not treat historical reports as current evidence.

已获用户授权，每个小任务通过验证后自动提交并正常推送，无需逐项询问。只纳入本任务的变更，核对暂存区、待推送提交及目标分支。禁止夹带他人工作、强推或绕过检查。推送受阻时保留本地提交，记录具体原因，未核实远端前不得报告已交付。

## 遗留迁移覆盖

历史计划和组件规格归入 `.context/archive/`，仅用于追溯。遇到分散的 Agent 资料时先核对来源、去重、迁移并修正引用。对外文档和原始验证产物由共享索引链接。

## 交付要求

说明实际变更、验证证据与未完成项。下一位 Agent 仅凭本仓库和用户请求应能接手。

# 高通过率与多 Agent 避坑规则 + 会话自动交接规则（Codex CLI / AGENTS.md）

用 Codex CLI 在 free.pirten.com 或者 pirten 开发时，从分工到测试都遵守以下 6 条规则。长任务接近任一上限的 75% 时，自动写好 `HANDOFF.md` 并提醒用户开新会话。

**本仓库的交接路径**。pirten 使用项目根目录的 `HANDOFF.md` 作为入口，首次交接时将该入口创建为指向 `.context/HANDOFF.md` 的相对符号链接。交接正文只维护一份。若根目录已有独立文件，先核对并保留已有进度，避免覆盖未合并的内容。xingchi 渠道仍按上文的轮次和路径规则执行。

## 高通过率与多 Agent 避坑硬规则（6 条）

1. **在同一会话里完成开发和验证**。每个独立会话都要完成真实的端到端编程任务，从改代码到跑测试。至少 2 轮用户交互、至少 15 轮有效历史助手消息，并有系统指令、有效工具声明、实际工具调用及配对结果。单轮问答、只查一行或不用工具的短活并入主会话，不要单独开会话或刻意凑轮数。
2. **多 Agent 不重复派发**。并行时，每个会话负责独立的模块或子任务，范围互不重叠。不要把同一道题或完全相同的提示词发到多个会话反复跑。重复任务不计入通过奖励。
3. **不压缩上下文，不中途换模型**。关闭客户端的自动压缩，也不要手动压缩（`/compact`）。同一会话不要切到非本站模型继续开发。
4. **用编程客户端接入**。允许合规的本地发前脱敏和不改写已发历史的外层会话交接。禁止刷量、历史折叠、上下文压缩、改写已发工具参数或回复、篡改推理密文。转发前拦截不产生普通判卷，录制后历史不完整可能免计或判失败。自动续接请开启「单次失败即停止」，避免循环创建短会话拉低通过率。选用 Codex CLI、Claude Code、OpenCode 或 Cline。支持 Responses 的客户端请用 `/v1/responses`。新版 Codex 用户请在 `~/.codex/config.toml` 顶层设置 `approvals_reviewer = "user"`，改由用户审批，停用本站未开放的自动审批模型 `codex-auto-review`。
5. **保护密钥、凭据和私有代码**。提示词、命令行输出、日志、单元测试和交接文件中严禁出现真实 API Key、Token、PEM 私钥、个人敏感信息、公司私仓代码或公司和客户的保密资料。建议用 [隔离启动脚本](https://free.pirten.com/isolation)，只开放当前项目目录。
6. **提前交接，别误点撤回**。网关仅按调用和输入上下文预警。建议在调用次数、历史助手轮数或输入上下文达到各自上限的 75% 时，按下方流程写好 `HANDOFF.md`，提醒用户开新会话。在「我的质量」页，撤回标有「不重复计奖」的合格会话不影响通过率。撤回其他已通过或待定的会话会记为未通过，拉低通过率。

## 会话自动交接硬规则

为避免触发单会话调用、助手轮数或输入上下文上限（本站不启用上下文压缩），请在长任务中严格执行以下交接流程。

1. **主动计数与预警**
   - 在连续开发与工具调用过程中，持续关注调用次数、助手轮数和输入上下文，分别计数。
   - 正常阶段专注于端到端代码修改、命令验证与排查，无需提前打断任务。
2. **触发交接时机（满足任一条件即执行）**
   - 调用次数或助手轮数达到各自上限的 **75%**，或收到 `X-Pirten-Handoff-Status: warn`（`rotate_required` 时直接换新会话）。
   - 自估当前上下文输入已接近 **上限的 75%**（长日志、大文件较多时提前触发）。
3. **交接动作（写入 `HANDOFF.md` 后停下）**
   - 立刻将当前进行中的最小改动收尾到可编译或可定位状态，不要在临近上限时开启新的大重构。
   - 在项目根目录创建或覆盖写入 `HANDOFF.md`，必须包含以下 5 节。
     1. **当前总目标与验收标准**。一句话说明最终要做成什么、怎么算通过。
     2. **已完成改动清单**。精确列出改过的文件路径、关键函数或符号与改动要点。
     3. **已运行验证与真实结果**。列出命令、通过项、当前仍存在的失败点与脱敏后的原样报错摘要。
     4. **未完成事项与下一步第一条指令**。按顺序写明新会话接手后立刻要做的 1～3 步，并附上可复制的续接开场白。
     5. **关键约束与已排雷结论**。明确不能碰的边界、已经试过但行不通的方案。
   - 写完 `HANDOFF.md` 后，告诉用户进度已保存，提醒用户开新会话，在控制台显示下方要求的开场白，然后停下。
4. **新会话接手规则**
   - 当用户要求阅读 `HANDOFF.md` 继续时，先完整读取 `HANDOFF.md` 与其中提到的关键文件，再从「下一步第一条指令」继续推进，不要重复做已完成的改动。
   - 全部任务验收完成后，可按需更新或清理 `HANDOFF.md`。

## 新会话一键续接开场白

旧会话终止时，根据当前任务进度填写具体子任务和可验证的验收结果。将同一句开场白写入 `HANDOFF.md` 第 4 节并在控制台显示，不留占位符。每次交接都根据最新进度重新生成。

以下示例对应 #13 已推送 GPUI 源修订、待验证下游消费的阶段。

> 请先阅读项目根目录的 HANDOFF.md，核对当前代码与已完成进度。本轮重点完成 #13 的 GPUI 固定修订消费验证，验收要求是独立宿主使用修订 `d777a29e` 和精确版本 `unicode-properties = "=0.1.5"` 构建并运行通过，Linux 原生依赖树不含 `gpui_web`，SDK 策略审计通过。请从对应的下一步继续，不要重复已经完成的工作。
