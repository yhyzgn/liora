# 任务 002 · 样板基线与 GitHub 问题

- 状态：进行中，[官方 GPUI 迁移](003_gpui_03.md)已完成，三组样板已备齐[首轮评审材料](../research/gallery-pilot-performance.md)，待评审
- 计划：`.context/plans/001_liora_macos_controls.md`
- 起点：2026-12-31，main 与上游均为 `b6ad17a4`，工作区干净。
- 规模：跨模块，按 issue 独立交付
- 依赖：固定 GPUI、原生 Gallery 与 GitHub 仓库
- 生产行为变更：基线无，修复分项记录

## 任务目标

将样板重设计和现存问题放进同一条验证路径。

## 范围

八个样板和下表 12 个问题。

## 非目标

不在此阶段改造 Markdown 与 PDFReader 的交互和排版。

## 预期文件

组件、主题、核心字体、图标、固定 GPUI 源及相应 Gallery、Docs 和回归测试。

## 验收标准

[GitHub Issues](https://github.com/yhyzgn/liora/issues) 开放项按模块归入计划。先验证当前版本能否复现，再修复、回归、编译、实际运行、审查、逐项提交推送。核实上游后用 GitHub Completed 关闭并回读状态。涉及多项诉求的 issue 全部通过才关闭。无 Done 标签，当前账号无法读取 Projects 字段。每次交接重新查询开放项及关闭原因，避免把本地进度误当远端状态。

| 编号 | 优先级与阶段 | 验收场景 |
|---|---|---|
| #5 | P0 B/C | Switch 回写、Input 回车读写自身，复核 Checkbox 和 Select，防止重复派发 |
| #7 | P0 A/B | 浅色主色和成功色各态用白色前景，实测对比度至少 4.8，保留深色和自定义策略 |
| #4 | P0 0/J | 基础控件关闭默认功能可编译，核对依赖树和各独立开关，保留默认完整体验 |
| #6 | P0 A/G | GPUI Linux 可变字体字重轴，比较中文 100/400/700 实际字形 |
| #8 | P1 A | 消除渲染时重复枚举字体，验证配置切换、自定义字体注册和回退 |
| #9 | P1 E/G | Shell 字体、字重和 Text/Title 父级回退链，覆盖可选中与静态文本 |
| #12 | P1 G | 静态文字不创建选区状态，保留显式选择及复制路径 |
| #10 | P1 A/E/F | Shell 中全窗 Portal、消息单次挂载、明暗对比、关闭后释放 |
| #11 | P1 K | GPUI Wayland 指定输出全屏，覆盖副屏、无指定和热拔插 |
| #13 | P1 0 | GPUI Web 已按目标隔离，消除精确锁，验证下游可共用 unicode-properties 0.1.5 |
| #14 | P2 E | 紧凑可调字号，Shell 与状态栏等高、单边线，无多余留白 |
| #15 | P2 B | Segmented 静默设值和可选内嵌常用图标，验证无本地资源的独立运行 |

## 验证

- Linux X11，Xvfb 1440×960，独立用户目录，`cargo build --locked -p liora-gallery --bin liora-gallery` 后启动 Gallery。在搜索框逐个输入 Button、Switch、Input、Segmented、Select、Popover、Sidebar、VirtualizedTable，按名称进入示例。Sidebar 搜索还匹配 Shell。浅色主按钮黑字、已选开关黑色滑块。虚拟表格示例显示总计 10000 行，可见 9 行。此值仅反映当前视口。
- `cargo test --locked -p liora-components --lib -- switch::tests select::tests segmented::tests virtualized_table::tests button::tests sidebar::tests popover::tests input::tests` 匹配 85 项，补充过滤 `virtualized_table:: sidebar:: popover::` 匹配 47 项，两组有重叠。集成测试 segmented_dispatch、overlay_behavior、input_textarea_dispatch、interaction_controls、simple_controls_render 共 14 项，均通过。
- 上述仅为功能基线。三组组合样板、全量变体、release 性能分布、macOS 和 Windows 设备验证待做。Markdown 与 PDFReader 专项仍后置。

## 风险与回滚

每项独立回退。[官方迁移](003_gpui_03.md)后沿用工作区锁定的官方独立 GPUI 修订，不恢复历史 `third_party/gpui`。跨层联动需一起回退。禁止改用本机路径或第二套 GPUI。回调需保持实体身份与调用约定，主题和字体要保留宿主覆盖。

## 完成记录

先按 #7 校准首批可见控件，其他问题按依赖和复现条件穿插处理。

### #7 · 浅色绿色前景

- 从 `9ce03a54` 开始，实操规范单独提交于 `6a371ad3`。主色和成功色共用绿色色族，保留实际填充色选前景的算法和深色配置。回退时同时恢复色族、主题页和对比度回归。
- Linux Xvfb 1440×960 实操 Gallery。首轮未可靠命中，按原图重新定位。Primary 和 Success 悬停、按下、释放移出逐帧取色，背景从 #107A4A 变为 #0E6E43、#0C5C38，再恢复。白字对比度依次约 5.38、6.31、8.07。首个 Switch 点击两次，白色滑块右→左→右，轨道绿→灰→绿。首个 Checkbox 点击两次，白色勾消失后恢复，切深色后为浅绿底深勾，切回浅色恢复。
- 兼容冒烟在 Markdown 段落插入 TEST，PDF 点击 Next 从 1/2 到 2/2。主题测试 10 项，Button、Switch、Checkbox 定向测试 36 项，Gallery 构建、Docs check_snippets 编译、格式和差异检查通过。未覆盖 macOS、Windows 或整套控件性能。

### #14 · 紧凑状态栏与 Shell 页脚

- 从干净的 `f00b057d` 集成基于 `b6ad17a4` 的独立工作树差异。旧 Gallery 的 StatusBar 主文案使用 14 px，详情 12 px，普通页脚和状态栏均绘制顶线。仅新增专用挂载方式，保留通用页脚的样式和尺寸。风险为布局挤压和交互失效，验证两种插槽替换、尺寸、分隔线和点击。回滚时一起撤销组件、示例、文档及回归测试。
- 验证复盘：首次统计全窗上边线得到 4 条，第二次脚本未改到源码，重复了原断言。第三次排除透明边线仍为 4 条。已验证的是宽高和正文、页脚、窗口边缘相接。全窗边线数不能代表页脚，退回到实际绘制边界，检查边线坐标、宽度及颜色，改测页脚所在区域并保留无边框反例。
- 定位到固定 GPUI 的 Window::paint_quad 将空心边框拆成四个同坐标的裁剪条。按裁剪区域核对顶边后，28 px 单线、无边框和 40 px 通用页脚替换均通过。Shell 与 StatusBar 9 项单测、simple_controls_render 7 项集成测试、Gallery、Docs 和 check_snippets 构建、格式及差异检查通过。
- Linux Xvfb 1440×960 实操 Gallery。对照旧版 StatusBar，主文案缩至 12 px。Shell 第二个示例在 y=833 仅一行分隔线，y=861 到达外框，恰为 28 px。点击 11.5 px 状态项 LF → CRLF → LF，首次仅文字区域变化，第二次恢复原图。普通页脚保留原样。未测其他操作系统。

### #4 · 基础控件可选依赖

- 从干净的 5592be58 开始。旧版 cargo tree 关闭默认功能仍直接包含 Hayro、Tree-sitter、Syntect、Mermaid、ureq 等。集成独立工作树中的八组开关、离线图片与纯文本降级。注意 Markdown 专用 Input 接口和后续 #5 的交集。保持默认 API，验证依赖树、各开关、默认及精简测试、原生精简消费路径。回滚需同步恢复清单、导出、降级实现和测试。
- cargo check --locked -p liora-components --all-targets 在默认、关闭默认及八组逐个启用时均通过。按 cargo tree -e normal --depth 1 核对每组实际增量与声明一致，精简直接依赖从 38 个降至 9 个。独立宿主不含 hayro、latex-rust、mermaid-svg、Syntect、Tree-sitter、vt100、二维码、ureq 或 aws-lc-sys。GPUI 自用的 resvg、usvg、tiny-skia 仍保留。未测 release 包大小与构建时间。
- Linux Xvfb 独立消费程序直接依赖关闭默认功能的组件库，沿用固定 GPUI 和应用根 AccessKit 补丁。实操输入 Lean42 并回车、打开开关、按 Apply、点状态栏，依次收到输入值、true、Applied Lean42 true 1 和状态项点击事件，底栏从 Applied 0 变为 Applied 1。组件库单测精简 893 项通过，默认 1217 项通过、1 项忽略。CI 加入独立精简测试，避免工作区默认功能合并。
- workbench_behavior、simple_controls_render、input_textarea_dispatch 精简 12 项、默认 14 项通过。Gallery、Docs、check_snippets 构建、SDK 策略审计、CI YAML 解析、格式与差异检查通过。唯一忽略项为已有手动 PDF 计时。

### #15 · Segmented 同步与常用图标内嵌

- 从干净的 3afb35eb 开始。旧版只有消耗自身的 value 构造方法，Lucide 路径固定携带开发机资源地址。集成保留实体的静默设值和默认关闭的 embed-common。核对焦点、同值选项、禁用与缺失值、回调次数和默认路径，运行 Gallery 及无资源独立程序。回滚同时恢复 API、生成器、示例、测试与文档。
- Segmented 8 项单测和 segmented_dispatch 1 项通过，含同值选项、禁用与缺失值、焦点和键盘路径。Linux Xvfb 实操 Gallery，Daily → Weekly → 恢复默认 → 再恢复，选中底片回到 Daily 并保持，仅收到一次 Selected: weekly。
- Lucide 默认及 embed-common 模式各 4 项测试通过，逐个核对 1703 个图标与资源字节。复制独立消费程序到空目录，在隔离挂载中隐藏整个用户目录、源码与 Cargo 缓存，以 IconAssetSource 成功加载 65 个内嵌图标，实点按钮后 Search 切换为 Settings。其余图标仍需外部资源。Gallery、Docs、check_snippets 构建、SDK 策略审计、格式和差异检查通过。未测其他操作系统。

### #5 · 受控回调的实体访问

- 起点 bbd4c31a，主工作区干净。Switch 已通过 4443cea7 在更新结束后派发，Checkbox 和 Select 也已有对应机制。先复测三者和 Input 回车读取自身。Input 旧签名同时传出可变实例与实体上下文，不能安全地再次借用；需保持既有调用约定并明确可重入入口。验证回车读写、替换监听、单次派发、默认换行和原生输入，回滚需同步还原 API、示例及测试。
- 已用真实按键复现旧 on_enter 对原实体 read 的 double_lease_panic。为保持现有签名，新增 on_submit / set_on_submit，提交回调接收同一实体、文本快照和 App，读写前释放借用。两类接口共用一个处理器，回调内替换后下次生效。旧 on_enter 只能直接用传入的可变引用，仍不能重借同一实体，故 #5 保持开放，尚未同意破坏兼容的签名变更。
- 组件定向单测 94 项通过，含 Switch 读写回滚、Checkbox 自禁用、Select 三种模式读写及 InputTag 等。input_textarea_dispatch 默认和精简各 3 项通过，覆盖回车读写、单次派发、替换处理器和默认换行。Linux Xvfb Gallery 第二个输入框依次输入 first、回车、second、回车，均清空并维持焦点，无需重新点击。Gallery、Docs、check_snippets 构建、格式和差异检查通过。

### #8 · 渲染时复用字体解析结果

- 起点 e568bccf，主工作区干净。已核对 UI 与显式代码字体每次查询均枚举全部字体。将已有默认代码字体缓存扩展到两组候选，在初始化、配置赋值和非空注册后同步更新。避免直接修改公开配置时读到旧值。验证回退、重绘、原生字体注册、配置切换及重复读取。回退时一并恢复缓存与加载入口。
- 接手时以上六个相关文件已有未提交差异，核对与 #8 范围一致。正常初始化的 UI 与显式代码字体共用一次枚举，连续 100 次读取命中缓存。直接修改公开配置且候选与缓存不符时重新查询，宿主应通过 set_font_config 刷新缓存及窗口。核心库 48 项通过，工作区所有目标检查通过，全量测试 1825 项通过、5 项忽略。Gallery、Docs、check_snippets 和原生字体示例构建、格式及差异检查通过。
- Linux Xvfb 中用隔离挂载隐藏优先级更高的 Consolas，运行 code_font_native_smoke。默认 Liberation Mono，配置覆盖后 MiSans 的 iiii / WWWW 分别为 16.256 / 63.68 px，动态注册 Lilex 后 UI 与代码字体均变为 Lilex，两段字宽均为 38.4 px。恢复系统策略后 UI 无覆盖，代码仍为 Lilex。未测其他系统或 release 帧耗时。

### #9 · Shell 与文字的字体继承

- 起点 fd883a50，主工作区干净。Shell 内容根未应用 UI 字体，Text 和 Title 的可选中文字从默认样式生成字形。验证配置切换、父级回退链、显式字体、标题粗体和静态文字，操作选区并复制。保留显式设置与代码字体优先级。回滚同时撤销 Shell、文字及其示例和回归。
- 新增测试先复现 Parent 被替换为 .SystemUIFont，再检查普通 Shell 子节点、正文、标题、局部覆盖和配置切换后的实际排版字体、字重及 CJK、Emoji 回退顺序。保持代码字体优先，GPUI 系统默认字体按未指定处理。
- Linux Xvfb 原生窗口中，Shell 指定 Liberation Sans，子容器指定 Liberation Mono 和中文回退。点击可选 Text、Title 并分别 Ctrl+A、Ctrl+C，从系统剪贴板回读两段中英文原文。初测标题与静态版本纵向相差 1 px，按 GPUI 的设备像素对齐行高后，正文和标题各自两种模式截图逐像素相同。未测其他平台和分数缩放。
- 组件单测 1219 项通过、1 项忽略，simple_controls_render 和 interaction_controls 共 8 项通过。Gallery、Docs、check_snippets 构建、格式和差异检查通过。

### #12 · 静态正文与标题

- 起点 62a539b7，主工作区干净。现有构造器默认可复制，关闭选择仍先哈希内容、格式化 ID。保留默认行为，新增 Text::label 与 Title::label，用调用位置提供无障碍标识。同行循环内需设置稳定 id。核对无选择状态、显式恢复选择、焦点和复制、静态文字视觉及文档标题。回滚时同步撤销两项入口和示例。
- label 直接以 GPUI 调用位置构造原生静态元素，不创建 SelectableText 实体。测试确认 60 fps 更新为 120 fps 后，原生标签及三级标题身份不变、内容更新。文档避免空字符串的额外散列，new 和 document 保持默认可选。
- Linux Xvfb 中分别拖动静态正文及标题并 Ctrl+A、Ctrl+C，剪贴板哨兵值未变。分别点击显式 selectable(true) 的 label 后执行相同快捷键，回读两段中英文原文，两组静态与可选文字逐像素一致。组件单测 1220 项通过、1 项忽略，两组集成测试 8 项通过。Gallery、Docs、check_snippets 构建、格式和差异检查通过。未做 release 性能定量和其他平台验证。

### #10 · Shell 中的 Portal 与消息

- 起点 99832734，主工作区干净。验证 Shell 默认右上角和普通根挂载的视口坐标、主动浮层点击、自动消息与原手动入口去重、两套配色及到期释放。保留已有手动消费队列的宿主和其他浮层顺序。回滚时一并恢复 Portal、消息、两个应用入口及文档。
- 验证复盘。原版在 480×320 窗口得到错误原点 (464, 16)。改用视口后原点、尺寸通过，但单次排队的按钮未收到点击。改为每帧重建时移动事件参数不完整，未执行运行断言。退回已验证的视口范围，核对 GPUI simulate_mouse_move 签名及 Portal 单帧消费约定，改用显式无按键移动和持续挂载，并用独立原生宿主交叉验证。
- 持续挂载的主动浮层按钮可点击。GPUI 测试平台默认 2×，绘制坐标需按设备缩放换算，修正断言后 480×320 全窗、自动消息、两次旧入口调用只显示一条、3 秒释放和空队列通过。Portal 与消息定向 10 项通过，组件、Gallery、Docs 测试合计 1594 项通过、3 项忽略。Gallery、Docs、check_snippets 构建、格式及差异检查通过。
- Linux Xvfb 640×360 原生 Shell 只挂载 PortalLayer，点击 Show 居中出现四条消息，点击 Dark 四条同步变色，过期后中心区域恢复纯背景。按截图中最深或最浅实绘前景像素估算，信息、成功、警告、错误在浅色的对比度约 5.41、5.36、9.75、4.98，深色约 10.39、13.09、13.43、7.83。未测其他系统或读屏播报。

### #13 · GPUI Web Unicode 依赖兼容

- 起点 f59d5761，主工作区干净。gpui_platform 已把 gpui_web 放在 wasm 条件下。验证跨目标依赖解析对精确锁的影响，保留最低版本、放宽补丁版本。先验证并交付内层 GPUI 工作区，再更新外层 Git 修订、锁、策略及示例，独立消费程序固定 0.1.5。风险为字形回退和重复 GPUI 类型。回滚先恢复应用固定修订再撤销源变更。
- 接手时已有 GPUI Web 清单、内层锁和任务起点的未提交改动。独立宿主精确要求 0.1.5，在旧 Git 修订 743b4658 复现与 =0.1.3 冲突。改为兼容 0.1.3 起的补丁版本，内层锁和宿主锁均只有 0.1.5。Linux 原生依赖树包含 gpui_linux，无 gpui_web。单独忽略内层工作区的构建目录。
- 内层 cargo build、cargo test -p gpui_web --lib --locked（19 项）及该包格式检查通过。Linux Xvfb 运行独立宿主，成功创建 GPUI Application，Emoji 和中文字符分类断言均通过。未运行浏览器或其他系统。下一步验证 Git 源消费。
- 消费端从 `c9388106` 接手，已有 10 处文件差异。比对确认仅切换到已推送的源修订 `d777a29e` 及更新 Unicode 锁。两份锁中各有一套 9 个 Liora 维护包，上游三个工具包仍来自 Zed。新增 CI 检查在旧修订精确选择 0.1.5 时复现 `unicode-properties = "=0.1.3"` 冲突，新修订通过。Linux Gallery 与独立宿主的普通依赖树均含 gpui_linux、无 gpui_web。
- 独立工作区固定 `gpui_platform` Git 修订、开启 x11 和 wayland，精确依赖 `unicode-properties = "=0.1.5"`。锁定构建后 Xvfb 运行，成功创建 Application 并验证 😀 与中字分类。SDK 策略和 11 项策略测试、工作区全目标检查、格式和差异检查、Docs 片段检查、门面与两应用构建通过。门面、核心、Gallery 与 Docs 共 290 项通过，另两项默认忽略的托盘用例在 Xvfb 单独通过。
- Linux 私有 Portal 的 system 场景验证亮暗反转及关窗重开。Xvfb 搜索并打开 Gallery 的 Segmented 示例，点击 Docs 的 Adoption Guide 并核实两页正文。未验证其他平台或浏览器。根目录 HANDOFF.md 以相对符号链接复用共享交接正文。

### #6 · Linux 中文可变字体的字重

- 起点 `76758dc9`，主工作区干净。核对 GPUI WGPU 的字体匹配、回退、字形缓存及光栅化。以系统 NotoSansCJK-VF.ttc 对比 100、400、700 和切回原值，覆盖直接选取和回退，保留静态字体匹配及原有应用配置。先在内层验证源，再固定外层 Git 修订验证真实消费。风险为错误复用其他字重或回退字体、度量和绘制不一致。回滚时先恢复消费端，再回退源码与测试。
- Wayland 验证复盘。原生 Xvfb 窗口已能实点三次并核对像素。两次 KWin 嵌套 X11 模式分别在强制软件和取消强制时提前退出，未能稳定提供输出。退回 KWin 虚拟模式后已看到 wl_output，创建窗口时出现 `Surface reports no supported texture formats for adapter`，实际选择 RADV。X11 截图不足以证明 Wayland，改用独立虚拟合成器和显式软件 Vulkan 驱动，在原生窗口派发鼠标并从同一后端读取排版后的字形。此方式不验证硬件显示或呈现帧率。
- 初测 `NotoSansCJK-VF.ttc` 的“中”在 48 px 下，100、400、700 共用 FontId(0)，灰度遮罩总和均为 56235。为 WGPU 加入按字重区分的实例，统一度量与绘制坐标。首次原生试验直接选字和 Noto Sans 回退已正常，系统默认仍固定 400。排查到主字体缺失、静态字体缺档时，请求在排版前丢失。保留公开的静态字体身份，独立缓存排版 ID。测试区分字体家族的别名，静态字形仍回到原 ID。
- 内层 GPUI 文本 47 项、Web 19 项、WGPU 默认及 font-kit 各 46 项通过。两种模式下额外显式运行真实可变字体测试，直接、缺失家族、静态主字体自动与显式回退的 100、400、700 均为 56235、136989、209914，切回 400 后恢复。受影响包构建、格式及差异检查通过。GPUI 内层有既有弃用、未用导入与死代码警告，未降级检查。
- Linux Xvfb 实点原生窗口 3 次，“中文测试”直接、自动回退、系统默认三行各自像素覆盖为 240252、587193、914682、587193，第二、四帧逐像素相同。KWin 虚拟 Wayland 配合软件 Vulkan，派发 3 次点击后系统默认“中”字遮罩总和也匹配四档序列。下一步固定消费端修订并复测。
- 消费端从干净的 `ee727e0d` 接手，根清单、锁、SDK 策略和示例同步固定此修订。独立宿主使用 liora-core 的 FontConfig::system()，精确锁定 unicode-properties 0.1.5。两份锁各有同源同修订的 9 个维护包，宿主 Linux 普通依赖不含 gpui_web。Xvfb 实点三次，三行像素覆盖均为 240252、587193、914682、587193，第 2、4 帧各行逐像素一致。虚拟 KWin 软件 Vulkan 派发三次点击，Wayland 默认中文遮罩为 56235、136989、209914、136989。
- 门面、Gallery、Docs 构建、工作区全目标、check_snippets 检查、SDK 审计与 11 项策略测试、格式和差异检查通过。门面、核心、组件和两应用 lib/bins 共 1499 项通过，另两项托盘测试在 Xvfb 通过，未运行手动 PDF 计时。Xvfb 操作 Gallery 搜索并点击 Segmented，Docs 点击 Adoption Guide，核对两页正文。未测其他平台和硬件呈现。

### #11 · Wayland 指定输出全屏

- 起点 `0d8ca6f7`，主工作区干净。GPUI 已按 display_id 查找输出，现有 XDG 全屏请求丢掉了该结果。验证双屏分别全屏、退出和重新进入、无指定及目标移除后的回退。保留 LayerShell、弹出层和其他平台行为。风险为失效输出、协议 ID 复用或回调时重借客户端。回滚先恢复外层固定修订，再撤销内层变更和测试。
- 在隔离 KWin 双虚拟输出（每屏 900×640，软件 Vulkan）复现旧版两个请求均为 nil，两个窗口都在输出 5。首次回归程序遗漏 Window 导入，补齐后复现，改为先退出原生事件循环再断言，避免在回调中失败时崩溃。只传输出后两窗口仍跨屏。协议记录显示首次 commit 早于 set_fullscreen，故改由 map_window 提交 XDG 顶层窗口，保留弹出层和 LayerShell 原时序。
- XDG 保存原输出 ObjectId，每次全屏时按当前注册表解析。内层 gpui_linux 和 gpui_platform 构建、57 项单测通过。显式运行 wayland_fullscreen 原生测试，初次和重新进入时两个窗口分别位于输出 5 和 6。独立宿主四窗口验证指定、未指定和无效 ID，禁用再启用 Virtual-1，显示数 2→1→2。协议共 16 次进入全屏，移除后及重用数字 ID 后均未请求过期目标。虚拟输出未覆盖硬件插拔或其他合成器。
- 改动 Rust 文件的 rustfmt 检查和差异检查通过。内层整包格式另有既存 gpui_linux/src/linux/x11/clipboard.rs:12 许可注释缩进差异，已比对起点且未修改无关 X11 文件。
- 消费端从干净的 `a23d4cfc` 接手，应用、SDK 策略、双语说明和示例统一固定到该修订。独立 liora-core 宿主初始化系统选项，四窗口重复同一套 KWin 测试。16 个请求与源验证一致，未指定和无效 ID 由合成器选择，移除后全部落在剩余输出，重连不会沿用失效的对象。两份锁均含同源 9 包及 unicode-properties 0.1.5，Linux 宿主普通依赖无 gpui_web。
- 私有 Wayland Portal 的 system 场景中，普通窗口明暗切换、关窗重开和反向切换通过。Xvfb 实操 Gallery 搜索并打开 Segmented，Docs 进入 Adoption Guide。门面和两个应用构建、SDK 审计及 11 项策略测试、工作区全目标和片段检查、外层格式及差异检查通过。lib/bins 1499 项通过，另两项托盘补测通过，未运行手动 PDF 计时。未测物理多屏、其他合成器或其他平台。

### 本轮交接核对

- main 已同步至 `72e73a02`。#6 消费提交 `0d8ca6f7` 和 #11 消费提交 `72e73a02` 已在远端核对，两项均回读为 Completed。12 个问题中仅 #5 开放。
- 在当前固定修订执行 `cargo test --locked -p liora-components --test input_textarea_dispatch`，3 项通过。单测中 Switch 回写和单次派发、Checkbox 键盘和指针自禁用、Select 回调读写均通过。Input::borrowed_handler 在 entity.update 内提供 &mut Input，旧 on_enter 的回调不可再次读写同一实体。保留签名和 on_submit 安全入口，未获破坏兼容的授权，未关闭 #5。可独立推进偏好设置样板。

### 组合样板一 · Gallery 偏好设置

- 起点 `17c86bb0`，main 与 origin/main 一致，工作区干净。回读仅 #5 开放。复核旧 on_enter 仍用 entity.update 包装直接借用，on_submit 在读取文本快照后派发，Switch 在更新后派发。input_textarea_dispatch 3 项和 Switch、Checkbox、Select 回调相关 14 项通过。保留旧签名和开放状态，不重复 #6、#11。
- 原版 Linux Xvfb 1440×960 搜索 Settings，页面标题重复，首个设置组没有侧栏或提交操作。在原页加入独立的偏好设置样板，保留原有示例。风险为主题重绘重建实体、草稿串值、预编辑误保存和键盘重复激活。验证明暗、双向 Tab、侧栏切换、输入和提交、连续十次开关及最终位置。回滚只撤销本项 Gallery 入口、样板与测试，不动 SDK。
- 在 Gallery 搜索 `Preferences` 或「偏好设置」进入 Settings UI。原有设置分组和敏感项示例仍在下方。Sidebar 中两行导航分别持有焦点，工作区各自持有 Input、Switch 和上次保存值。Enter 与保存按钮共用提交路径，去掉首尾空白，拒绝空名和未完成的预编辑。只在当前示例存活期间保留，不写宿主配置。
- [明暗焦点对照](../../evidence/gallery-preferences-focus.png)按侧栏、输入框、开关、按钮从上到下排列。Linux X11，Xvfb 1440×960，软件 Vulkan，调试构建。实点个人空间，Tab 聚焦团队空间，Enter 切换，Tab 输入带空格的名称，Enter 保存。再 Tab、空格开关、Tab、空格保存，Shift+Tab 原路返回。上下方向键往返后，名称、开关和保存状态保留。按钮按住拖出释放仍显示未保存，重新点击后显示已保存。侧栏选中文字初测浅色对比度约 4.29，改用 active 后明暗分别约 5.60、5.82；主按钮约 5.38、13.09。
- 两种主题下均用 Fcitx5 输入 zhongwen，候选窗打开时点击开关转移焦点，随后以 40 ms 间隔连点十次。外部候选窗在 Xvfb 中仍可见，文字没有提前写入，返回输入框选词后仅追加一次「中文」。首次 450 ms 抓帧曾捕获深色滑块距终点 1 px，改在 1.3 秒后取样。两套主题连点前后 785×227 样板区域逐像素一致，滑块位置与独立关闭态完全相同，开启态滑块在右侧。只验证终态，不据此推断真实动画时延。
- `cargo test --locked -p liora-gallery` 通过 64 项库测试与 24 项二进制测试，默认忽略的托盘用例在 Xvfb 单独通过。新增两项 GPUI 回归，逐次核对十次键盘切换、主题重绘、草稿隔离、预编辑保护、空名退回焦点。四控件定向单测 60 项、Docs 的 component_docs_cover_gallery_registry_coverage、Gallery 构建和格式检查通过。未测 macOS、Windows、读屏、减少动态效果和 release 性能。此处仅交付偏好设置样板的功能基线。

### 组合样板二 · 工具栏筛选

- 起点 `ce5b347f`，main 与上游一致，干净。先隔离普通 Select 的候选高亮和已提交状态。原实现用两者的并集绘制同一种底色。验证方向键、Esc、重开、确认与焦点，保留搜索和多选行为。随后在 Gallery 的 Segmented 页组合三控件，验证真实过滤结果、弹层退出与键盘往返。风险为误提交、焦点丢失和弹层遮挡。两项独立回滚，先撤销 Gallery 样板再按需撤销普通 Select 绘制及对应说明。
- 普通 Select 新回归在旧实现报缺少候选边框。新实现仅给已选项着色，候选项加不占布局的边框。首次断言受弹层淡入透明度影响，测试使用减少动态效果比对终态，原生窗口按正常动效验证。Linux Xvfb 1440×960 明暗两次，Gallery 搜索「固定选项」打开 Banana，Home 后按三次下键，Grape 标框而 Banana 保留底色。Esc 后焦点留在 Banana，Enter 重开边框回到 Banana，再选 Orange 确认成功。Select 23 项、组件单测 1222 项（含前述 23 项，另忽略既有 PDF 计时）、Gallery 和 Docs 定向 4 项、两个应用构建、Docs 片段检查、格式和差异检查通过。
- 从 `53dd8c13` 开始，Gallery 搜索 Toolbar 进入 Segmented 页。六条样例任务按状态和项目过滤，Popover 显示当前条件与命中数，Tab 离开时关闭。重置静默同步保留的两个实体。最初数组转 Vec 需要 Clone，改为直接转移选项所有权。
- [明暗对照](../../evidence/gallery-toolbar-filters.png)从上到下为状态切换、候选导航、条件详情、空结果。Xvfb 1440×960，选首项后连续右右左右右右到「进行中」剩 3 条。Tab 后三次下键到「使用指南」，Esc 退出仍 3 条，列表区域逐像素一致。下两次并确认「客户端」剩 2 条，Enter 打开详情显示 2/6，Esc 焦点仍在按钮。Shift+Tab、End、Enter 得到空结果，重置恢复 6 条。鼠标打开详情后点外部，画面恢复。自动化另验证弹层 Tab 离开、按空格重置。
- Gallery 构建、90 项测试含托盘补测、segmented_dispatch 和 overlay_behavior 共 5 项、Docs 注册表覆盖、格式和差异检查通过。本项为原生组合功能基线，沿用现有 Segmented 选项绘制和 Popover 动效。连续移动底片、减弱动效对照及 release 性能仍待专项验证。

### 官方 GPUI 0.3 上的样板复验 · 2027-01-01

- 从干净的 main 和远端 `8976b739` 恢复任务。先排除新版焦点、弹层和重绘回归，再继续密集数据浏览。只更新验证记录及截图，可独立回退，不改 SDK。GitHub 仅 #5 开放，#6、#11、#13 回读为 completed。保留 #5 旧回车借用约定，回写用 on_submit。上游四项 Linux 差异见[迁移记录](003_gpui_03.md)。
- 重新构建 Gallery，库测试 65 项通过，含两项偏好设置和一项筛选回归。复核迁移期间实操的偏好设置明暗截图，开关十连切前后、拖出取消和工作区往返断言通过，侧栏和按钮对比度与前述记录一致。没有重复输入法实操。segmented_dispatch 和 overlay_behavior 合计 5 项、格式检查通过。
- Linux Xvfb 1440×960，官方 0.3 重新实操[工具栏](../../evidence/gallery-toolbar-filters.png)。两种主题从 6 条开始，右右左右右右到进行中 3 条，Tab 后下三次预览使用指南，Esc 前后未展开的列表像素一致。下两次确认客户端剩 2 条，Tab、Enter 展示 2/6，Esc 后详情按钮保留焦点环。Shift+Tab、下、End、Enter 得到空列表，重置恢复 6 条。点击详情再点外部关闭，结果区与初始画面逐像素相同。未发现需修改旧样板的功能回归。

### 组合样板三 · 密集数据浏览

- 从干净的 main 和远端 `784cd248` 开始。先修复 VirtualizedTable 行标记占用布局造成的列错位，再独立交付 Gallery 十万行样板。原版 Xvfb 1440×960 下第三张表的选中行右移，首张表静态宣称 9 行可见，实际 300 px 视口只够约 6 行。风险包括标记盖住点击、固定列错位、重绘重置列表和全量创建。验证表头及行坐标、原生滚动和选择、明暗、改宽和焦点往返、真实构建数。按提交分别回退，保留排序和加载更多能力。
- 组件回归先在旧版得到选中单元格横坐标 30 px、表头 26 px。左边框挤占行宽，且后续上分隔线覆盖了标记色。改用绝对定位的行内色条，固定列、表头和表体共用主题分隔色。补充坐标和绘制颜色断言，Docs 说明两态重叠时的优先级。15 项表格测试、Docs 加载更多回归、双应用构建、片段检查、格式和工作区全目标检查通过。Xvfb 下滚动第三张表，核对第 2/4/6 行选中及第 9 行活动标记，明暗切换后列位置保持一致。工作区测试 1834 项通过，0 失败，7 项按默认配置忽略。
- Gallery 从干净的 `83da7272` 开始。以十万行明细替换首张万行表和静态性能数字，行数、当前行来自实际数据，建行次数由定向测试记录，避免生产渲染路径自触发刷新。保留原万行末行回归并扩到千行和十万行。独立回退本次 Gallery 提交即可恢复旧样板。
- 进入 VirtualizedTable 页，首张表支持点击、上下键、Home、End 和「定位当前行」。原生滚轮初测同时带动外页，用已挂载 ListState 的滚动回调阻止重复传播，补了外页偏移和表头位置回归。[明暗实操](../../evidence/gallery-virtualized-table.png)在 Linux Xvfb 下边滚边从 1440 改到 1120，选第 18 行，Tab 往返及切换窗口回来表体像素一致。End 到第十万行，改回宽屏滚离，再定位和 Home 回首行。
- 三档 1000、10000、100000 行，表高 360 px，首列实测顶部、中间、底部一次重绘分别构建 8、12、10 行，可见均为 8 行。回归另验证中部 7 px 偏移保持。Gallery 构建、91 项测试通过，默认忽略 3 项，Docs 注册表覆盖、格式和差异检查通过。只验证建行范围，未据此推断 release 帧率。

### 鼠标与键盘焦点提示

- 起点 main 与上游 `66da33df`。Xvfb 实点深色偏好设置的 Switch，移开鼠标后仍保留主题色外框。按用户要求排查其他非编辑控件，沿用官方 GPUI 的输入方式判定，保留键盘提示和真实焦点。风险为误隐藏展开、选中和编辑状态、改变 Tab 顺序或布局。验证两主题指针与键盘交替、连续切换、禁用和原生窗口，按本项提交独立回退。
- 同轮原生检查发现 Radio 和 RadioGroup 的零模糊焦点阴影会填满透明区域，遮住单选圆点或给整组选项铺主题色。纳入相同焦点样式修复，使用不参与布局的空心轮廓，保留自定义渲染器接收的真实焦点。复测方向键和指针切换。
- 旧版绘制回归在浅色 Switch 点击后实测外框为 true，预期 false。新版 Switch、普通 Select、Cascader 用官方 focus_visible。Checkbox、CheckboxGroup、Radio、RadioGroup、Calendar 和 DatePicker 的子元素按同一 GPUI 键盘输入条件绘制。实际焦点、点击和按键派发不变，展开态、选中态、悬停与 Input 编辑边框独立保留。更新七页 Docs，无需变更调用或重建实体。
- [原生明暗对照](../../evidence/gallery-keyboard-focus.png)前五行依次是鼠标关闭、空格开启、Tab 到保存、Shift+Tab 返回、再次点击关闭后 40 ms 间隔连点十次。Linux X11，Xvfb 1440×960，软件 Vulkan，调试构建。两主题均实测开关局部点击与移开、空格与反向 Tab、十连切前后逐像素相同。末尾为 Radio 和 RadioGroup 的空心键盘焦点。另实操单选按钮组、复选框及卡片和按钮组，鼠标与键盘交替时选中状态可辨。Calendar、DatePicker 的活动框随方向键出现，鼠标移动后消失。Select、Cascader 鼠标展开和 Esc 后触发器高亮，移开恢复普通边框。
- GPUI 绘制断言同时识别圆角边框与直角按钮的裁切色带。禁用日期按 0.55 透明度比较，日期选择器测试关闭入场动态以检查终态，原生窗口保留正常动效。134 项定向测试通过。双应用构建、全目标检查、Docs 片段检查、格式及差异检查通过，工作区 1838 项通过、0 失败、7 项默认忽略。没有复测其他操作系统或读屏。三组功能基线已完成，第一道评审所需动效和 release 性能证据仍待专项交付。

### 第一道评审准备 · 选中底片、动效与同机对照

- 从干净的 main 和上游 `b0b61882` 开始，保留该提交的 release Gallery 作对照。按样板方案检查分段底片、快速反向与减少动态效果，再录制三组样板并对照同机性能。风险为不等宽选项错位、文字跳动、选中事件延后和持续重绘。检查真实布局与绘制、键盘、指针、减少动态效果及静止成本。各交付可按提交独立撤回，不改变 #5 兼容约定和 GPUI 依赖。
- 旧版 Segmented 在 64 ms 的新断言中已经跳到终点。改用 GPUI 的同一条临界阻尼弹簧驱动底片，按当帧两项的实测横坐标和宽度插值，避免等宽假设、旧坐标缓存和文字淡入。值、回调、焦点仍立即更新。初测集成用例发现禁用项底片需单独保留半透明度，修复后用模拟时钟分别验证中途反向、终态及运行中减少动态效果。
- `cargo run --release --locked -p liora-gallery --bin liora-gallery -- --reduce-motion` 仅在本进程要求 GPUI 减少动态效果。去掉最后的参数可录正常动效。非系统偏好联动验证。Linux X11 Xvfb 1440×960、软件 Vulkan、浅色、相同时间表分别录制，左为默认，右为减少动态效果。每段 9 秒，60 fps 是录制采样率。原始无损帧的 19 个稳定时刻逐像素一致，发布的 H.264 经过有损压缩。
  - [偏好设置](../../evidence/gallery-motion-preferences.mp4)切到团队、Tab 编辑 Studio、空格反向、鼠标十连切、保存并往返。首次开关采到 7 个位置，减少动态效果仅起点和终点。
  - [工具栏筛选](../../evidence/gallery-motion-toolbar.mp4)方向键反向、预览、Esc 取消、确认客户端、查看 2/6。首次选中底片采到 5 个位置，减少动态效果仅起点和终点。录制后仅调整禁用选择的透明度，录屏路径不含禁用选择。最终 release 另实操两主题，两模式的反向终态与 Esc 后结果区域均逐像素一致。
  - [十万行浏览](../../evidence/gallery-motion-table.mp4)窗口 1120×960，滚至第 18 行，上下键、End 到 100000、滚离、定位、Home。滚动直接由滚轮控制，两种模式均无额外惯性。
- Segmented 9 项与 segmented_dispatch 1 项、Gallery 91 项通过（默认忽略 3 项），release Gallery 和调试 Docs 构建、Docs 片段检查、格式和差异检查通过。三段录屏可完整解码。同机性能对照单独记录，未进行平台真机验收。

### 关闭 Gallery 时释放根实体

- 对照 `b0b61882` 与 `0e46a26d` 的同机采样中，旧版偏好设置页移除窗口 500 ms 后根视图弱引用仍可升级。检查 `Gallery::wire_shell_controls` 中搜索、主题和语言回调的反向持有。风险为窗口重建期间丢失状态或失效回调继续访问实体。验证销毁、重建、键盘交互与实际原生窗口释放。仅调整 Gallery，回退时可单独撤销本项。性能资料在后续单独交付。
- 新增 `closing_gallery_releases_the_root_and_shell_controls`，在 `0e46a26d` 的原实现上复现根实体未释放。把三个回调改为弱引用后，根视图和三个控件的弱引用均无法再升级，窗框切换保留状态的回归也通过。未改变 SDK、公开回调签名或窗口重建方式。
- Gallery 调试构建、92 项测试、格式及差异检查通过，默认忽略 3 项。Xvfb 1440×960 真实输入 Settings、点击过滤结果、深色、English、中文、浅色，搜索和当前页保持。KWin 虚拟屏上的 release 偏好设置实操 13 次空格，切后台再全屏遮挡，移除窗口 500 ms 后已无法升级根视图。

### 同机 release 对照

- 从干净 main 与上游 `0e46a26d` 开始，对照保留的 `b0b61882` release。仅交付本机测量及可复现条件。风险是把录屏采样率或无输入的窗口当作实际帧表现。先校验每条交互，再交替测量。回退只需撤销本项记录与对应工具。
- 采样环境预检。Xvfb 不能直接通过 DRI3 呈现到独显或集显。KWin 虚拟输出可读取 AMD 引擎计时，但直接在内部 Xwayland 执行 XTest、发送核心鼠标事件、发送 Tab 后输入均未进入目标页。放弃三种直接注入方案，检查外层输入和画面，再决定可测范围。
- 回到已验证的应用内按键路径，在导出副本中用 GPUI 选页，分开派发按下与抬起。合并窗口更新时回调改变但截图不变，间隔 21 ms 后两版的开关、筛选项与首行均按预期变化。保留[预检截图](../../evidence/gallery-pilot/preflight.png)，正式测量去除截图和生命周期探针。
- [五轮同机对照与评审材料](../research/gallery-pilot-performance.md)汇总明暗截图、键盘路径、三段动效录屏、按页分位数、进程资源及复现方法。30 组共 25,614 次绘制，超过 16.67 ms 的绘制为 0。按键至后续提交共 11,870 对，99 次超过 33.33 ms。该代理指标不代表屏幕实际呈现。三页未触发计划的回退复测规则。
- 整理复现入口时精简导出漏了 Linux 桌面资源，改用完整导出。生命周期检查暴露根实体滞留，独立修复 `0db238f9` 后复跑三页。各页在静止、后台、完全遮挡时均无新增绘制，移除窗口后根实体释放，详情弹层 100 次开关后焦点与视图释放断言通过。五轮数据只比较修复之前的两个提交。未做跨平台、真实呈现或全量变体验收。
- 两个历史版本与修复版的实验副本均通过 release 构建。整理版采集器另跑修复版三页生命周期和新版工具栏单轮 310 次切换，验证按键消费、提交配对、采集结束确认。未用整理版重跑整套五轮。核对 30 条原始记录的轮次、样本数、分位与表格，检查相对链接、Rust 格式、Python 语法和 Bash 语法。回读 GitHub 仍仅 #5 开放。
