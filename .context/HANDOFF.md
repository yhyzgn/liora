# Liora 会话交接 · 2026-12-31

## 1. 当前总目标与验收标准

按[控件重设计计划](plans/001_liora_macos_controls.md)和[任务 002](tasks/002_controls_baseline.md)解决影响样板的 GitHub 问题，在 Gallery 完成[三组八个控件](proposals/controls-pilot.md)的明暗、交互、键盘与性能对照。首轮评审前不扩展到其余模块，Markdown 和 PDFReader 专项后置。

## 2. 已完成改动清单

- 偏好设置从 main 与 origin/main 同步的 `17c86bb0` 开始，主工作区干净。12 个问题已有 11 个关闭，仅 #5 开放。#13 消费端 `76758dc9` 已核对。
- #6 源 `ee727e0d` 在 third_party/gpui/crates/gpui/src/text_system.rs 与 gpui_wgpu/src/cosmic_text_system.rs 保留请求字重并传给字形渲染。消费提交 `0d8ca6f7`，已关闭。
- #11 源 `a23d4cfc` 在 third_party/gpui/crates/gpui_linux/src/linux/wayland/client.rs 和 window.rs 增加 connected_output，调整 map_window 和 toggle_fullscreen。回归见 third_party/gpui/crates/gpui_platform/tests/wayland_fullscreen.rs。消费提交 `72e73a02`，已关闭。根清单与锁、SDK 策略和测试、双语 README、门面、Docs 和 AccessKit 示例使用同一源修订。
- 本次提交在 apps/liora-gallery/src/demos/settings_demo/preferences.rs 增加原生双工作区偏好设置，在同名子目录 tests.rs 添加交互回归。Gallery 搜索 Preferences 进入 Settings UI，草稿和保存只留在当前示例。
- #5 已有 `e568bccf` 提供 Input::on_submit。本轮只复核兼容性，未修改签名。

## 3. 已运行验证与真实结果

- #6 独立宿主使用 FontConfig::system()，Xvfb 实点三次，直接、回退及系统默认三行中文均区分 100、400、700，切回 400 后逐像素恢复。虚拟 Wayland 字形遮罩依次为 56235、136989、209914、136989。
- #11 内层 cargo build、57 项单测、显式 wayland_fullscreen 测试通过。KWin 虚拟双屏与软件 Vulkan 上，源及 Git 消费宿主四窗口分别验证指定、未指定、无效目标，禁用和重启副屏后 16 次请求均符合预期。普通 Wayland 窗口重开和主题切换通过。未测物理插拔及其他合成器。
- 两次消费端均通过工作区全目标、片段检查、SDK 审计和 11 项策略测试、构建、1499 项 lib/bins 测试与 2 项托盘补测、Gallery 和 Docs 导航。手动 PDF 计时未执行。外层格式、改动文件 rustfmt、差异检查通过。内层整包 cargo fmt --check 仍报告既有 `Diff in …/gpui_linux/src/linux/x11/clipboard.rs:12`，未修改该许可注释。
- #5 在最终修订上 input_textarea_dispatch 3 项通过。旧 on_enter 中再次借用同一实体仍会触发 double_lease_panic，原因见任务记录。
- 偏好设置的[明暗焦点图](../evidence/gallery-preferences-focus.png)和[复验记录](tasks/002_controls_baseline.md)已更新。Linux Xvfb 键鼠、Fcitx5、拖出取消、十次快切及工作区往返通过。输入法外部候选窗在切到开关后仍可见，回到输入框选词只追加一次。Gallery 89 项含托盘补测、四控件 60 项、Docs 注册表覆盖及格式检查通过。

## 4. 未完成事项与下一步第一条指令

1. 执行 `git status -sb && git worktree list && gh issue list --state open`，核对 #5 和最新用户要求。
2. 保留 crates/liora-components/src/input.rs 的旧 on_enter 调用约定，需实体回写时用 on_submit。未确定破坏性变更前保持 #5 开放。
3. 偏好设置功能基线已完成。后续按用户指定范围推进工具栏筛选、密集数据浏览，或补录正常和减少动态效果、macOS、Windows 与 release 性能。尚未达到八控件整体评审条件。

> 请先读取 AGENTS.md 和 .context/HANDOFF.md，核对当前工作区。偏好设置样板已通过 Linux 明暗、键盘、焦点和十次快切验证，后续按本次指定范围继续。保持 #5 旧接口兼容，不重复 #6、#11。

## 5. 关键约束与已排雷结论

遵循[工程规范](system/conventions.md)。保留 target/issue-14、target/issue-4、target/issue-15 独立工作树。GPUI 先交付源，再固定 Git 修订，禁止本机路径进入发布清单。Wayland 仅传输出仍会错屏，全屏请求还要先于首次顶层提交。旧 on_enter 直接提供可变实例，延后整个回调仍需重新持有该借用。每项验证、提交、推送后核对远端，全部诉求通过才关闭。
