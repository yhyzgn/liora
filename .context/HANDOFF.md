# Liora 会话交接 · 2027-01-02

## 1. 当前总目标与验收标准

按用户要求恢复[计划 001](plans/001_liora_macos_controls.md)与[任务 002](tasks/002_controls_baseline.md)，已在官方 GPUI 0.3 上复验前两组样板，加入十万行密集数据浏览并修复鼠标操作后的残留焦点框。功能基线与第一道设计评审分开记录。用户要求样板之后继续逐控件验收，每项验证、推送后自动进入下一项。

## 2. 已完成改动清单

main 已推送偏好设置 `ce5b347f`、Select `53dd8c13`、工具栏 `c9f4aee9`、[官方迁移](tasks/003_gpui_03.md) `8976b739`。VirtualizedTable 行标记修复 `83da7272`，十万行样板 `66da33df` 加入 Browse 实体、键盘导航及定位。`b0b61882` 让 Switch 等九个控件按 GPUI 输入方式显示焦点提示，Radio 和 RadioGroup 改为空心轮廓。`0e46a26d` 补齐 Segmented 选中底片和动效录屏。`0db238f9` 消除 Gallery 搜索、主题和语言回调对根实体的循环引用。#5 签名修复 bb9ec5f5、#16 Spinner 绘制 2c800307 已推送。最近查询 GitHub 无开放项。Autocomplete 候选焦点与释放已推送 bb31e179，见[任务 002](tasks/002_controls_baseline.md#autocomplete-候选提交与输入焦点)。Mention 的候选释放与撤销已推送 43475e9d。SearchableList 已推送 b68afc06，结果复用及滚动复位证据见[任务 002](tasks/002_controls_baseline.md#searchablelist-查询活动行与滚动)。

## 3. 已运行验证与真实结果

Gallery 构建和 65 项库测试通过。复核迁移中的明暗偏好设置截图和断言，重跑原生工具栏连续导航、预览取消、确认筛选、详情焦点和外部关闭。见[复验详情](tasks/002_controls_baseline.md#官方-gpui-03-上的样板复验--2027-01-01)。[密集数据](tasks/002_controls_baseline.md#组合样板三--密集数据浏览)三档建行数、嵌套滚轮、改宽、定位和焦点往返通过，当时 Gallery 91 项通过。[焦点专项](tasks/002_controls_baseline.md#鼠标与键盘焦点提示)在 Xvfb 明暗实操，开关十连切前后像素一致，键盘接续及单选组轮廓通过。工作区 1838 项通过，0 失败，7 项默认忽略。关闭释放修复后重跑 Gallery 92 项通过、3 项默认忽略。三页 release 对照 30 组，共 25,614 次绘制、11,870 次按键。修复版单独验证 100 次详情弹层及三页关窗释放。未验证 macOS、Windows、真实触控板或物理呈现。

## 4. 未完成事项与下一步第一条指令

先用 `git status -sb && git log -2 --oneline` 核对现场。[第一道评审材料](research/gallery-pilot-performance.md)含明暗截图、按键路径、动效录屏与同机对照表。[FindBar](tasks/002_controls_baseline.md#findbar-导航取消和编辑恢复) 明暗导航与选区恢复已验证。[TreeSelect](tasks/002_controls_baseline.md#treeselect-分支筛选与焦点) 已核对折叠、筛选、选中和焦点。[Transfer](tasks/002_controls_baseline.md#transfer-批量往返与焦点) 已通过批量往返、键盘与拖出取消验收。[Cascader](tasks/002_controls_baseline.md#cascader-选项与清空的释放时机) 已验证明暗释放和焦点。[Calendar](tasks/002_controls_baseline.md#calendar-今天标记与跨月网格) 已验证今天标记与焦点。[Upload](tasks/002_controls_baseline.md#upload-拖放重试与进度) 已验证原生拖放和进度。[DatePicker](tasks/002_controls_baseline.md#datepicker-跨年范围与翻月) 已验证跨年提交与取消。TimePicker 和 DateTimePicker 已通过明暗、键盘、释放和贴边验收，证据见任务 002 的各控件记录。Operation 禁用动作、窄窗布局及键盘焦点已实操，见任务 002。禁用动作已推送 f249e4a8。明暗状态文字已推送 c2ed09b5，Form 提交校验已推送 4d64c0d8。Dialog 顶层正反 Tab 循环已推送 dc4050de。Drawer 四向入场已推送 062819d5。轻量面板示例 9e91d42f 已推送。Drawer 深色标题与长标题已推送 ec056988。MessageBox 已推送 4be8b3bc。Popconfirm 已推送 26ccbcd2。盘点修复 858518b6 已推送。Tooltip 已推送 6bbfb817，工作区 1910 项通过、7 项忽略。HoverCard 双目标切换、键盘进入与卸载验证通过。HoverCard 已推送 edaae083。Tour 目标跟随、遮罩及卸载验证通过，工作区 1913 项通过，7 项忽略。Tour 目标跟随已推送 b557a24c，键盘循环与拖出取消已验证。Tour 键盘修复已推送 8cb9f473。Alert 明暗、关闭与重排已验证。Alert 已推送 8361d4d9。Message 清空和焦点已验证。Message 已推送 13e8db21。Notification 监听释放及单独窄窗已验证。Notification 已推送 2b729a32。窄窗混合反馈已验证。混合反馈已推送 dfd252ca。Loading 延迟和释放已验证。Loading 已推送 3fa7112a。Spinner 场景动画和离屏停帧已验证。Spinner 已推送 5bb3740c。Skeleton 成组动效与替换位移已验证。Skeleton 已推送 12417a7d。Progress 密集更新和终态已验证。Progress 已推送 3a83ff5d。Empty 窄窗、条件构建和键盘接续已验证。Empty 已推送 8a79c20c。Result 长文案、多动作和详情切换已验证。Result 已推送 9126c526。表格加载动画用例已改为检查场景图标。表格测试已推送 66ec9140。G 组段落字体继承和布局复用已验证。段落已推送 46e46255。Label 目标关联、必填与禁用状态已验证。Label 已推送 5830f3f6。Kbd 平台组合键及 115 px 换行已验证。Kbd 已推送 4942abfe。Link 激活与焦点已验证。Link 已推送 a7a23056。HighlightedText 字符簇与对比度已验证。HighlightedText 已推送 45bcccb0。SelectableText 选词、选行和单次失焦已验证。SelectableText 已推送 cf5c79fe。SelectableTextGroup 百块正反拖选与释放通过。SelectableTextGroup 已推送 5dbc839a。Divider 分数缩放和焦点通过。Divider 已推送 0e105366。Card 阴影、底栏和裁剪通过。Card 已推送 ebae3ef3。GroupBox 放大字体通过。GroupBox 已推送 bde4c6d5。Container 留白和布局通过。Container 已推送 bb3ee59c。Flex 换行和 Tray 窄窗通过。Flex 已推送 9939202b。Grid 断点往返通过。Grid 已推送 f26582f6。盘点注释误关联已修复。盘点已推送 a464f2fc，Row 极窄和奇数宽度通过。Row 已推送 a23b9761，Col 嵌套边缘通过。Col 已推送 d05d91ea，Space 空项与单项通过。Space 已推送 ad06a787，Accordion 快速切换通过。Accordion 已推送 a7253487，Collapse 隐藏内容回归通过。Collapse 已推送 b6a6e555，Table 和 VirtualizedTable 表头已支持键盘排序。Table 已推送 aba18266，Tree 折叠焦点与方向键通过。Tree 已推送 1efed642，VirtualizedTree 十万节点与嵌套滚动通过。VirtualizedTree 已推送 2d0262a0，VirtualizedList 插入与拖动通过。前项已推送 4242b4d6。List 长编号与悬挂缩进已验证。List 已推送 356feb4f，Descriptions 窄窗多列已验证。Timeline 已推送 ed7ad6be，Tag 已推送 e6455355，Badge 已推送 8abaa9c1，Statistic 已推送 422061b0，Timer 已推送 7ef286c7，Avatar 首字回退与同步图集共享已验证，并已建立全库独立审计矩阵 `.context/research/gpt-audit-matrix.md`。下一项是 Image 异步资产加载、引用计数缓存淘汰与无 CPU 裁剪。几何、动作、信息密度与逐控件性能仍按计划验收。样板材料仅覆盖对应场景。

> 请先读取 AGENTS.md 和 .context/HANDOFF.md，核对 Git 后从任务 002 的当前控件继续，按计划补全变体、明暗交互与性能证据。

## 5. 关键约束与已排雷结论

官方 GPUI 固定修订与四项已接受的 Linux 限制见[迁移说明](../docs/gpui-latest-upgrade.md)。#5 已按用户授权统一 Input::on_enter、set_on_enter 与 on_submit 的实体签名，保留下游迁移示例。不要重复实施 #6、#11、#13。保护 target/issue-14、target/issue-4 和 target/issue-15。按[工程规范](system/conventions.md)独立验证、提交、正常推送和核对远端。
