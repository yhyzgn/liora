# Liora 会话交接 · 2027-01-01

## 1. 当前总目标与验收标准

按用户要求恢复[计划 001](plans/001_liora_macos_controls.md)与[任务 002](tasks/002_controls_baseline.md)，已在官方 GPUI 0.3 上复验前两组样板，加入十万行密集数据浏览并修复鼠标操作后的残留焦点框。功能基线与第一道设计评审分开记录。

## 2. 已完成改动清单

main 已推送偏好设置 `ce5b347f`、Select `53dd8c13`、工具栏 `c9f4aee9`、[官方迁移](tasks/003_gpui_03.md) `8976b739`。VirtualizedTable 行标记修复 `83da7272`，十万行样板 `66da33df` 加入 Browse 实体、键盘导航及定位。Switch 等九个控件按 GPUI 输入方式显示焦点提示，Radio 和 RadioGroup 改为空心轮廓。AGENTS.md、计划与当前任务已恢复指针，更新[工具栏明暗截图](../evidence/gallery-toolbar-filters.png)。

## 3. 已运行验证与真实结果

Gallery 构建和 65 项库测试通过。复核迁移中的明暗偏好设置截图和断言，重跑原生工具栏连续导航、预览取消、确认筛选、详情焦点和外部关闭。见[复验详情](tasks/002_controls_baseline.md#官方-gpui-03-上的样板复验--2027-01-01)。[密集数据](tasks/002_controls_baseline.md#组合样板三--密集数据浏览)三档建行数、嵌套滚轮、改宽、定位和焦点往返通过，Gallery 现有 91 项通过。[焦点专项](tasks/002_controls_baseline.md#鼠标与键盘焦点提示)在 Xvfb 明暗实操，开关十连切前后像素一致，键盘接续及单选组轮廓通过。工作区 1838 项通过，0 失败，7 项默认忽略。尚未验证本轮 macOS、Windows、真实触控板和 release 性能。

## 4. 未完成事项与下一步第一条指令

先用 `git status -sb && git log -2 --oneline` 核对现场。三组功能基线和焦点专项已完成，已补齐 [Segmented 底片与三组对照录屏](tasks/002_controls_baseline.md#第一道评审准备--选中底片动效与同机对照)，待完成同机 release 性能对照。第一道设计评审仍待进行。

> 请先读取 AGENTS.md 和 .context/HANDOFF.md，按任务 002 继续三组样板的同机性能验证，保留已验证的指针与键盘焦点行为。

## 5. 关键约束与已排雷结论

官方 GPUI 固定修订与四项已接受的 Linux 限制见[迁移说明](../docs/gpui-latest-upgrade.md)。#5 的旧 Input::on_enter 保留借用约定，回写使用 on_submit。不要重复实施 #6、#11、#13。保护 target/issue-14、target/issue-4 和 target/issue-15。按[工程规范](system/conventions.md)独立验证、提交、正常推送和核对远端。
