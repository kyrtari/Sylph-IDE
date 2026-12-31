---
name: Sylph IDE
description: Zephyr RTOS 的轻量桌面工作台——安静、克制的「静风」仪器台风。
colors:
  mint-signal: "#60d9bc"
  mint-hover: "#83e5ce"
  ink-on-mint: "#0d2725"
  canvas-night: "#10191f"
  panel-night: "#101c23"
  rail-night: "#0c161d"
  chrome-night: "#13202a"
  field-night: "#13212a"
  line-hairline: "#273741"
  border-strong: "#3c505c"
  text-frost: "#d7e5e9"
  text-soft: "#b0c4cf"
  text-muted: "#91a9b6"
  hover-slate: "#20323b"
  selection-teal: "#163b3d"
  error-coral: "#ff9f92"
  amber-folder: "#efb872"
  green-comment: "#72d6b0"
  violet-symbol: "#b4abf0"
  blue-type: "#86bde4"
  number-coral: "#e7a587"
  gutter-slate: "#8196a2"
typography:
  display:
    fontFamily: '"Segoe UI", "Microsoft YaHei UI", sans-serif'
    fontSize: "27px"
    fontWeight: 500
    lineHeight: 1.25
  headline:
    fontFamily: '"Segoe UI", "Microsoft YaHei UI", sans-serif'
    fontSize: "21px"
    fontWeight: 600
  title:
    fontFamily: '"Segoe UI", "Microsoft YaHei UI", sans-serif'
    fontSize: "15px"
    fontWeight: 600
  body:
    fontFamily: '"Segoe UI", "Microsoft YaHei UI", sans-serif'
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.45
  label:
    fontFamily: '"Segoe UI", "Microsoft YaHei UI", sans-serif'
    fontSize: "12px"
    fontWeight: 400
  brand:
    fontFamily: '"Segoe UI", "Microsoft YaHei UI", sans-serif'
    fontSize: "16px"
    fontWeight: 600
  section:
    fontFamily: '"Segoe UI", "Microsoft YaHei UI", sans-serif'
    fontSize: "17px"
    fontWeight: 500
  body-lg:
    fontFamily: '"Segoe UI", "Microsoft YaHei UI", sans-serif'
    fontSize: "14px"
    fontWeight: 400
  micro:
    fontFamily: '"Segoe UI", "Microsoft YaHei UI", sans-serif'
    fontSize: "11px"
    fontWeight: 400
  mono:
    fontFamily: '"Cascadia Mono", Consolas, "Microsoft YaHei UI", monospace'
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.6
rounded:
  none: "0px"
  sm: "3px"
  md: "4px"
  lg: "5px"
  full: "50%"
spacing:
  "2xs": "4px"
  xs: "6px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
  "2xl": "24px"
components:
  button-primary:
    backgroundColor: "{colors.mint-signal}"
    textColor: "{colors.ink-on-mint}"
    rounded: "{rounded.lg}"
    padding: "0 15px"
    height: "30px"
  button-primary-hover:
    backgroundColor: "{colors.mint-hover}"
  button-outline:
    backgroundColor: "{colors.canvas-night}"
    textColor: "{colors.text-frost}"
    rounded: "{rounded.md}"
    padding: "5px 10px"
  input:
    backgroundColor: "{colors.field-night}"
    textColor: "{colors.text-frost}"
    rounded: "{rounded.md}"
    padding: "4px 9px"
    height: "32px"
  tab-active:
    backgroundColor: "{colors.canvas-night}"
    textColor: "{colors.text-frost}"
    rounded: "{rounded.none}"
    padding: "0 11px"
    height: "41px"
  tab-idle:
    backgroundColor: "{colors.panel-night}"
    textColor: "{colors.text-soft}"
    rounded: "{rounded.none}"
    height: "41px"
  badge:
    backgroundColor: "{colors.canvas-night}"
    textColor: "{colors.text-soft}"
    rounded: "{rounded.none}"
    padding: "2px 8px"
  dialog:
    backgroundColor: "{colors.canvas-night}"
    textColor: "{colors.text-frost}"
    rounded: "{rounded.none}"
    padding: "20px"
    width: "min(480px, 90vw)"
  page-rail-item:
    backgroundColor: "{colors.panel-night}"
    textColor: "{colors.text-frost}"
    rounded: "{rounded.md}"
    padding: "8px 9px"
  page-rail-item-selected:
    backgroundColor: "{colors.selection-teal}"
    textColor: "{colors.mint-signal}"
  page-switch:
    backgroundColor: "{colors.field-night}"
    textColor: "{colors.text-frost}"
    rounded: "{rounded.sm}"
  page-tag:
    backgroundColor: "{colors.canvas-night}"
    textColor: "{colors.text-muted}"
    rounded: "{rounded.sm}"
    padding: "0 6px"
---

# Design System: Sylph IDE

## Overview

**Creative North Star: "静风工作台 (Still-Air Workbench)"**

Sylph 的界面应当像一台校准过的桌面仪器：底面沉静、分隔清楚、读数精确，让人和代码本身占据注意力。整个工作台没有装饰性的插画、渐变或卡片堆叠，只有四档深青灰底色、1px 发丝线和一种薄荷青信号色；颜色、阴影和图标都只在传递状态或标出当前动作时出现。

这是一间一直开着灯的工作间，而不是一张需要被欣赏的海报。窗口由固定尺寸的横梁（49px 顶栏、41px 标签栏、26px 状态栏）和可拖拽的分隔条组成，代码、日志、串口和诊断结果各自在面板里滚动。信息密度偏高，但节奏依靠 12px 的次级信息和等宽字体保持可读；中文界面文案短而直接，动词开头，不带营销腔。

**Key Characteristics:**
- 深色优先的双主题：深青灰四档底面（canvas / panel / rail / chrome）+ 唯一薄荷青信号色
- 完全平面的工作区：无投影，靠 1px 分隔线与底色分层；投影只属于浮层
- 小控件、直角为主：圆角上限 5px，控件高度集中在 28–32px
- 等宽字体承担「事实」：路径、日志、命令、寄存器、哈希、镜像信息
- 克制的动效：全界面只有索引/校验中的旋转指示，其余无过渡动画
- 图标统一 Lucide，1.65 线宽，13–18px（活动栏 21px）

## Colors

默认深色主题，冷调深青灰底上只有一种薄荷青信号色；浅色主题把同一组角色映射到雾白与深松石绿，角色语义不变。

### Primary
- **薄荷青 Mint Signal** (#60d9bc，浅色 #00786b；hover #83e5ce / #006358): 唯一强调色。用于主按钮、焦点环、当前标签顶边、选中行左侧 2–3px 内标尺、活动栏选中图标、链接式文字动作和索引/成功指示。置于其上的文字为深墨绿 #0d2725（浅色为 white）。

### Neutral
- **夜潮墨 Canvas** (#10191f，浅色 #ffffff): `--canvas`，编辑器、页面与对话框底面。
- **深潭 Panel** (#101c23，浅色 #f5f8fa): `--panel`，侧栏、输出面板、工具坞、标签栏和次级按钮底面。
- **舱壁 Rail** (#0c161d，浅色 #ecf1f5): `--rail`，最左活动栏。
- **顶盖 Chrome** (#13202a，浅色 #f5f8fa): `--chrome`，标题栏与底部状态栏。
- **输入底 Field** (#13212a，浅色 #ffffff): `--field`，输入框与下拉框底色。
- **雾线 Line** (#273741，浅色 #d8e2e8): `--line`，1px 分隔线、面板边界、标签分隔、表格行线。
- **重线 Border** (#3c505c，浅色 #bdccd6): `--border`，控件描边、滚动条滑块、命令面板外框。
- **霜白 Text** (#d7e5e9，浅色 #18253a): `--text`，正文与标题。
- **柔灰 Soft** (#b0c4cf，浅色 #374f64): `--soft`，次级文字、未激活标签、说明段落、`kbd`。
- **哑灰 Muted** (#91a9b6，浅色 #4b6174): `--muted`，时间戳、计数、占位、图标与弱提示。
- **悬停青灰 Hover** (#20323b，浅色 #e6edf2): `--hover`，按钮与行悬停底色。
- **选中深青 Selection** (#163b3d，浅色 #d9f0ed): `--selection`，选中行、列表高亮与悬停强调底色。

### Semantic & Syntax
- **珊瑚红 Error** (#ff9f92，浅色 #b32128): `--error`，错误文本、失败/取消徽标、未绑定断点、危险按钮描边。
- **琥珀 Amber** (#efb872，浅色 #98550a): `--folder`，文件夹图标、警告徽标与警告日志行。
- **薄荷绿 Comment** (#72d6b0，浅色 #047961): `--comment`，成功/通过徽标、注释色。
- **信号青 Teal / 淡紫 Purple / 天蓝 Blue / 珊瑚橙 Number** (#58d3b9 / #b4abf0 / #86bde4 / #e7a587；浅色 #006f66 / #7344b1 / #155db7 / #b34426): `--teal` / `--purple` / `--blue` / `--number`，语法高亮、构建指标与文件类型字母。
- **行号灰 Gutter** (#8196a2，浅色 #647588): `--gutter`，编辑器行号与边栏。
- **编辑器调试装饰**: 断点圆点 `#e45353`（空心环=未绑定，实心点=已绑定）；当前执行行 `rgba(225,175,12,.23)` 底色配 `inset 3px 0 #dbad21` 左侧标尺。仅在 Monaco 画布内使用。

### 浅色主题映射
浅色主题不是简单反色：`--canvas #ffffff`、`--panel #f5f8fa`、`--rail #ecf1f5`、`--chrome #f5f8fa`、`--field #fff`、`--line #d8e2e8`、`--border #bdccd6`、`--text #18253a`、`--soft #374f64`、`--muted #4b6174`、`--hover #e6edf2`、`--selection #d9f0ed`、`--accent #00786b`、`--on-accent white`、`--accent-hover #006358`、`--error #b32128`、`--gutter #647588`、`--highlight #e7f5f3`、`--folder #98550a`、`--comment #047961`、`--purple #7344b1`、`--teal #006f66`、`--blue #155db7`、`--number #b34426`。

### Named Rules
**The One Signal Rule.** 每个视野只允许一个薄荷青焦点：强调色用于当前动作、当前选中与焦点环，不做大面积装饰底色（主按钮除外）。

**The Four-Surface Rule.** 层次只由 canvas / panel / chrome / rail 四档底色加 1px `--line` 分隔线构成；不新增第五档布景底色。

**The Text Ladder Rule.** 正文 `--text`，说明与次级信息 `--soft`，时间、计数、占位与提示 `--muted`；同屏文字不超过这三级（错误与警告例外）。

## Typography

**Display / Body / Label-Mono Fonts:** 界面使用 Windows 自带 `"Segoe UI", "Microsoft YaHei UI", sans-serif`（根字号 13px / 行高 1.45），等宽使用 `"Cascadia Mono", Consolas, "Microsoft YaHei UI", monospace`；不打包 Web 字体，终端用 `Consolas, "Microsoft YaHei UI", monospace`。

### Hierarchy
- **Display** (500, 27px / 1.25): 仅欢迎页产品名 `h1`。
- **Headline** (600, 21px): 页面标题——双栏索引页左栏 `h1`（设置、环境、构建配置、运行信息）与页头可直接重命名的名称输入框（环境名称、配置名称）。
- **Title** (600, 15px；对话框与品牌 16px；欢迎页 `h2` 17px / 500；侧栏标题 14px / 600): 卡片与区块标题、对话框标题、侧栏标题。
- **Body** (400, 13px / 1.45；页面大输入与部分标题 14px): 全局正文、标签页、按钮、树行、表单标签；构建配置页大输入框与下拉为 14px 等宽。
- **Label** (400, 12px；极小标签 11px): 元信息、状态栏、徽标、`kbd`、说明小字、日志流标签；11px 还用于双栏页的眉题（`.pg-cap`）、标签（`.pg-tag`）、偏好行与字段的辅助说明、路径提示和分组注脚；日志 `stream` 与断点 `binding` 同为 11px。
- **Mono** (400, 12–13px): 路径与命令 12px；日志 13px / 1.6；终端 13px；串口输出 13px / 1.65；Monaco 编辑器默认 15px、行高 1.55×，可在设置中调 11–22px。
- **Icons**: Lucide 线性图标，`stroke-width: 1.65`，常规 13–18px；活动栏 21px，工具按钮 15px，状态栏 12–15px。

### Named Rules
**The Quiet Type Rule.** 字重只用 400 / 500 / 600（文件图标字母为 800）；不用超大字号或字重制造层级，层级交给底色、分隔线与 12px 次级信息。

## Layout

固定桌面工作台，不做移动端单栏回退；最小可用宽度按 975px 设计（左右栏同时容纳的阈值）。

- **外壳**: 顶栏 49px（三列 `minmax(0,1fr) auto minmax(0,1fr)`）；主网格 6 列 `49px | --left | 0 | minmax(0,1fr) | 0 | --right`，行 `minmax(0,1fr) | 0 | --output | 26px`；底部状态栏 26px。
- **面板尺寸**: 活动栏 49px（按钮 48px 高）；左侧栏默认 252px（190–430px）；右侧工具坞默认 392px（270–540px）；底部输出默认 201px（最小 80px，终端 140px，串口/调试 195px；最大 500px 与 `height-316` 取小）；标签栏 41px；输出面板头部 38px（停靠右侧时 41px）。
- **全页双栏（设置 / Zephyr 环境 / 构建配置）**: `pages.css` 提供统一的 `.pg-split`：左栏固定 208px（`--panel` 底 + 1px 右分隔线），右栏为单一滚动面板（`.pg-scroll`），内容只在面板内滚动。页头 `16px 28px 6px`（21px 可重命名标题 + 20px 高标签 + 12px 说明），页体 `16px 28px 22px`（构建页顶部为紧凑 8px），底部固定 53px 操作栏（`--canvas` 底 + 1px 顶线：左侧 12px 状态、右侧按钮）。设置页左栏为分组索引（外观 / 代码编辑器 / 索引与缓存 / 任务日志，点击与滚动联动 `aria-current`），底部固定重置/完成与持久化提示；环境页与构建页左栏为列表（`.pg-list` 条目：6px 状态点 + 名称 + 11px 摘要）与新建入口，底部分别为环境说明或复制/删除按钮。欢迎页仍为 760px 居中单栏。
- **表单网格**: 双栏页 `.pg-grid` 为 `repeat(2, minmax(0, 1fr))`、间距 10px / 16px，可选字段跨两列；偏好行（`.pg-row`）左文右控件，右侧控件列 `flex: 1 1 400px; max-width: 430px` 右对齐，路径输入组 200–330px；页头名称输入随内容自适应 96–300px。欢迎页与对话框 `dl` 保持 65–84px 标签列。
- **断点与容器查询**: 顶栏在 1140px 与 940px 两级收拢（隐藏品牌字、按钮文字与窗口按钮宽度）；布局在 975px 决定左右栏是否同时显示；欢迎页 `@container 610px` 双列转单列；串口与调试面板 `@container 550px` 工具条换行、三栏转纵列；调试面板条目列在容器内自适应；双栏页在 `.pg-pane` 上建容器查询（≤760px 偏好行改为纵向、路径输入占满整行，≤560px 两列表单、探测结果与主题卡片转单列）。
- **间距节奏**: 4 / 6 / 8 / 12 / 16 / 20 / 24px；树行与工具标题 28px 高，工具栏按钮与欢迎页条目 30px 高，页面级表单控件统一 32px 高（`--control-height`）。

### Named Rules
**The Fixed Chassis Rule.** 工作面由 49 / 41 / 26px 的固定横梁和可拖拽分隔条组成，内容只在各自面板内滚动，页面不产生外层滚动。

**The Split Index Rule.** 全页设置类页面一律「左 208px 索引 + 右单一滚动面板」：分页导航、条目列表与新建入口放左栏，操作按钮集中在 53px 底部操作栏或左栏底部，不在正文顶部散落工具行，也不用卡片堆叠承载分区。

## Elevation & Depth

**平面发丝线（Flat Hairlines）**：工作区完全平面，没有投影、卡片抬升或渐变；层次只来自四档底色（canvas → panel → chrome / rail）与 1px `--line` 分隔线。阴影是「浮层」的专属语言——只有模态对话框、命令面板和 Monaco 右键菜单才有投影。

**Shadow Vocabulary**
- `0 5px 16px #0002` — 信任、保存冲突、放弃修改等确认对话框。
- `0 5px 16px #0003` — Monaco 右键菜单。
- `0 6px 20px #0003` — 命令面板。
- `0 6px 26px #0003` — 烧录确认对话框与落盘日志查看器。
- 遮罩：`::backdrop #15182040`（对话框）、`#1518201c`（命令面板）。
- 内标尺（不是阴影，是选中信号）：`inset 3px 0 var(--accent)` 用于活动栏与标签拖放位置；`inset 2px 0 var(--accent)` 用于树行、环境页当前项；编辑器断点/执行行用 `#e45353` 与 `#dbad21`。
- 动效：全界面只有一处持续动画——Sylph Sense 索引与页面校验中的 `RefreshCw` / `LoaderCircle` 以 `1s linear infinite` 旋转；系统开启 `prefers-reduced-motion` 时停用；无过渡/缓动曲线。

### Named Rules
**The Flat Bench Rule.** 工作平面永远平面；看到投影就意味着「这是会挡住工作区的浮层」。

**The Signal, Not Shadow Rule.** 用 accent 内标尺与 `--selection` 底色标记当前项，不用阴影或抬升表达选中。

## Shapes

- **直角为主**: 标签页、树行、活动栏、面板、对话框、徽标、日志行均为 0 圆角。
- **4px**: 全局按钮、输入框、下拉框、命令面板外框。
- **3px**: 紧凑工具按钮、调试面板输入框。
- **5px**: 顶栏主按钮/烧录/停止按钮、Monaco 右键菜单。
- **50%**: 未保存标签的圆点指示。
- **描边**: 一律 1px；控件用 `--border`（强）或 `--line`（弱），输入框用 `--border`；无 2px 外框。
- **焦点**: `outline: 1px solid var(--accent); outline-offset: -1px`（全局 `:focus-visible`）。
- **分隔条**: 视觉线宽 0，指针命中区约 6px（`margin-inline: -3px`）；hover / focus 时显示 `--accent` 并 58% 不透明度。
- **折角**: 树与 details 用 6px 边框折角，展开时旋转 90°；Lucide `ChevronRight` 旋转 90° 表示展开。

## Components

### Buttons
小而准的文字按钮，透明底、悬停换底。默认按钮无边框、圆角 4px、hover 为 `--hover`；`theme.css` 提供两个共享意图类：`.primary`（`--accent` 底 + `--on-accent` 字，hover `--accent-hover`，`border-color: transparent`）与 `.secondary`（`--panel` 底 + 1px `--line`，hover `--selection`）。顶栏主按钮额外高 30px / `padding: 0 15px` / 圆角 5px；页面内非主按钮用 `--canvas` 底 + 1px `--border`，hover 转 `--selection`；停止按钮用 `--error` 描边与文字；禁用态统一 `opacity: .5` 且不改色。顶栏图标按钮 30px 高，选中（`aria-pressed="true"`）转 `--accent`。

### Inputs & Selects
`--field` 底、1px `--border`、4px 圆角；页面级表单控件统一 32px 高（`--control-height`），构建配置页用 14px 等宽字，环境页与紧凑面板继承正文字体；存储设置输入 13px 等宽；`checkbox`/`radio` 使用 `accent-color: var(--accent)`；错误提示 `--error` 12px，辅助说明 `--muted` 12px，可选中文本。

### Tabs
标签栏 41px，`--panel` 底，底部 1px `--line`；标签右侧 1px 分隔线；激活标签 `--canvas` 底、`--text` 字、顶部 2px accent 边；输出面板改为底部 2px accent 下划线的 `role="tab"`；拖拽插入位置显示 3px accent 竖线；预览标签斜体，未保存标签在关闭位显示实心圆点，悬停/聚焦时换回 `×`。

### Activity Rail & Tree
49px 竖栏，图标 21px；选中项转 `--accent` 并带 3px 左内标尺；设置齿轮固定在底部。树行 28px 高，缩进 24 / 44 / 60px 分级，hover `--hover`，当前项 `--selection` 底 + `--accent` 字 + 2px 左内标尺；行尾操作按钮仅 hover / focus-within 出现。

### Panels & Tool Dock
输出面板与工具坞头部 38–41px，`--panel` 底 + 1px 分隔线；工具坞标题按钮 28px 高、12px/600、左侧折角（展开旋转 90°）；工具条目本体 12px，节标题栏 `--panel` 底 + 顶部 1px 线；状态栏 26px，`--chrome` 底 + 顶部 1px 线，12px 字，项内边距 9px，左端命令面板按钮为 accent 色。

### Dialogs
原生 `<dialog>` 模态，共享基础样式定义在 `theme.css`：`--canvas` 底、1px `--line`、直角、`padding: 20px`，默认阴影 `0 5px 16px #0002`，`::backdrop #15182040`。宽度三档：`min(480px, 90vw)`（信任、文件操作与保存冲突、放弃修改）、`min(550px, 90vw)`（烧录确认）、`min(920px, 92vw)`（落盘日志，使用 `0 6px 26px #0003`）。标题统一 16px/600；说明 `--soft`，行高 1.6–1.7；键值 `dl` 用 65–84px 标签列 + 等宽值；底部按钮右对齐 `gap: 8px`，取消/次要在左（`.secondary`），主操作在右（`.primary`）。

### Command Palette
顶部居中 `min(520px, 90vw)`，`margin: 5vh auto 0`，`--panel` 底、1px `--border`、4px 圆角、阴影 `0 6px 20px #0003`；搜索行 `--canvas` 底 + 1px accent 描边，输入框透明无框；列表项 `padding: 4px 9px` 左右分布标题与快捷键，选中项 `--selection` 底 + `--text` 字；列表右侧快捷键 12px `--muted`。

### Status Badges & Empty States
徽标 12px、1px 描边、直角、`padding: 2px 8px`：通过/成功 `--comment`，警告/运行 `--folder`，失败/取消 `--error`。空状态几乎都是单行 `--muted` 文本（「暂无输出」「暂无构建日志」「暂无断点」「未发现串口」）；唯一有独立版式的空状态是欢迎页（Logo 44px + 产品名 27px + 双列「开始 / 常用快捷键」+ 最近工程列表）。

### Full Pages: Split Index
三个全页设置视图（工作台设置、Zephyr 环境、构建配置）共用 `pages.css` 的 `pg-*` 组件，外观按「左栏索引 + 右侧单一内容面板」组织：

- **左栏（`.pg-rail`）**: 208px、`--panel` 底、右侧 1px `--line`；顶部 `18px 16px 8px`，11px 眉题 `--muted` + 21px `h1`；标题右侧 `.pg-rail-tools` 放 28px 图标按钮（环境页：删除 `.pg-btn.quiet` 幽灵图标 `--muted`、hover 转 `--text`，不抢眼；新建 `+`）。`.pg-nav button` 32px 高、4px 圆角、13px `--soft`，选中项 `--selection` 底 + `--accent` 字 + 2px 左内标尺（`--selection-rail`）。`.pg-item` 列表项 `padding: 8px 9px`、4px 圆角，6px 状态方点（`--comment` 正常 / `--folder` 警告 / `--muted` 50% 空闲），名称为 13px/500、摘要 11px `--muted` 单行省略；选中项换 `--selection` + 2px 左标尺 + `--accent` 名称。新建入口用虚线 22px 方框图标 + `--muted` 文案；左栏底部（`.pg-rail-foot`）用 1px 顶线与上方分隔，放次要按钮行（复制/删除、重置/完成）或 11px 持久化提示。
- **页头（`.pg-head`）**: 名称输入框 `.pg-title-name` 34px 高，hover / focus-within 才出现 1px `--line` 与 `--panel` 底，右侧 13px 铅笔图标 `--muted`；输入宽度随内容自适应 96–300px。标签 `.pg-tag` 20px 高、11px、3px 圆角、1px `--line`：强调 `accent`（`--selection` 底 + `--accent`）、`ok`（`--comment`）、`warn`（`--folder`）、`bad`（`--error`）；提醒条 `.pg-notice` 为 `--panel` 底 + 1px `--line` + 4px 圆角。页头不放整段说明文案。
- **按钮（`.pg-btn`）**: 30px 高 / 13px（`sm` 28px / 12px），含图标时 14–15px、`gap 5–6px`；默认透明底 `--soft` 字 hover `--hover`，`outline` 为 `--panel` 底 + 1px `--line`，`primary` 为 `--accent` 底 + `--on-accent` 字；图标按钮 28–30px 见方；`quiet` 为 `--muted` 幽灵图标（低频危险动作，不用红色或强调色，hover 仅转 `--text`）。
- **偏好行（`.pg-row`）**: 最小 46px 高、7px 上下内边距、底部 1px `--line`（末行无线）；左侧 13px 标题 + 11px `--muted` 说明；右侧 `.pg-switch` 32×18、3px 圆角、`--field` 底 + 1px `--border`、12px 方钮，`aria-checked="true"` 时 `--accent` 底并把方钮右移 14px 换成 `--on-accent`；`.pg-stepper` 30px 高，中间 36px 等宽读数、两端 28px 步进按钮、右侧 11px 单位；`.pg-igroup` 32px 高输入组（输入透明无框 + 29px 内嵌图标按钮，focus-within 用 `--accent` 描边）；路径行搭配 `保存`（primary sm）与 `恢复默认`（outline sm），行内状态 12px，出错转 `--error`。
- **主题卡（`.pg-theme-grid`）**: 两列 12px 间距、每卡 96px 高 mini 界面预览（独立示意色板，不跟随当前主题），选中项 `--accent` 描边 + 6px 单选方点，标签行仅 13px 名称。
- **字段与分组**: `.pg-group-head` 12px/600 + 11px 说明 + 右侧发丝线；`.pg-grid` 两列为默认，`.pg-input` 32px 高（等宽 12px），多行参数用 `.pg-textarea`（最小 54px、`padding 7px 9px`、可纵向拉伸）+ 11px `.pg-hint` 说明；`.pg-select-wrap` 右侧 14px `ChevronDown`，`.pg-fbtn` 为 30×32 图标按钮（选目录 / 选文件）；字段状态行 11px：有效 `--comment` + `CircleCheck`、无效 `--error` + `CircleAlert`、留空 `--muted` 纯文本；冲突提示 `--error` 11px，候选路径链接为 11px 等宽 `--accent`。自动探测填入后字段下方显示 11px `--muted` `.pg-source`（「自动填入 · 来源：…」）；多候选用 `.pg-cand-row`（等宽 `--accent` 候选按钮 + 11px `--muted` 来源说明 `.pg-cand-src`）；全局说明用 `.pg-notice.pg-discovery` 多行段落；空状态 `.pg-rail-empty` 为 12px `--muted` 说明 + 28px outline 按钮。
- **探测、校验与任务**: 探测结果 `.pg-probe` 为 `--panel` 底 + 1px `--line` + 4px 圆角，两列 56px 标签；构建页概览条 `.pg-ov` 底部发丝线，状态项 12px（ok 带 `--comment` 图标、失败 `--error`），快照 11px 等宽 `--muted`，操作按钮贴右；校验结果 `.pg-check` 沿用 panel 底与发丝线，阻断时描边转 `--error`；「工程与探测详情」用 12px `ChevronRight` 展开按钮 + panel 详情面板；最新任务区用 15px 标题 + 20px 徽标 + 12px 等宽 `--muted` 元信息，指标（Flash / RAM）12px 等宽 `--teal`，明细 `dl` 72px 标签列、值 12px 可选中，构建参数用 `.pg-params` 按 overlay / conf / 参数三行排列（11px `--muted` 标签 + 等宽值），诊断行为 11.5px 等宽按钮（error `--error` / warning `--folder`），ELF 段表 12px 发丝线表格。

### Logs, Terminal, Serial & Debug
日志区 `padding: 9px 18px`，等宽 13px/1.6，可选中；行号/时间列 `--muted` 右对齐 min-width 26px，流标签 11px 大写；错误行 `--error`、警告行 `--folder`、可点击诊断行 hover 转 `--accent` 并加 `--hover` 底。串口条 12px，控件紧凑，输出 `pre` 13px/1.65，连接按钮为描边动作样式。终端由 xterm 渲染，主题跟随 `--canvas` / `--text` / `--accent` / `--terminal-selection` 计算值。调试面板工具栏按钮紧凑（`3px 5px`），三栏（断点 / 调用栈 / 寄存器）在 550px 容器下改为纵列，区块标题 12px/600 带底部分隔线。

## Do's and Don'ts

### Do:
- **Do** 用 `--canvas` / `--panel` / `--chrome` / `--rail` / `--field` 与 1px `--line` 建立层次，保持工作区平面。
- **Do** 把 `--accent` 留给当前动作、选中、焦点与关键状态；主按钮之外不做大面积强调色铺底。
- **Do** 用 `--mono` 展示路径、日志、串口输出、命令、寄存器、哈希与镜像信息。
- **Do** 中文文案保持短句、动词开头，沿用现有术语：工程、构建配置、Zephyr 环境、Zephyr 工作台、Sylph Sense、烧录、串口、开发辅助工具、专注模式。
- **Do** 只保留必要的引导与安全提示；字段标签、占位符与按钮已说明的不再加整段说明文案，空状态用一句话（如「尚未保存环境」「尚无构建记录」）。
- **Do** 为所有可交互元素保留 `:focus-visible` 焦点环（1px accent，offset -1px）与 `:disabled` 的 0.5 透明态。
- **Do** 在深浅两套主题下同时核对对比度；浅色主题使用 `--accent #00786b`、`--canvas #ffffff`、`--panel #f5f8fa`、`--text #18253a`。
- **Do** 浮层只使用现有四档阴影：`0 5px 16px #0002`、`0 5px 16px #0003`、`0 6px 20px #0003`、`0 6px 26px #0003`。
- **Do** 图标统一 Lucide 线性图标，`stroke-width: 1.65`，常规尺寸 13–18px（活动栏 21px）。
- **Do** 双栏页用 12px/600 分组标题 + 11px 注脚 + 1px 发丝线分隔（`.pg-group-head`）代替卡片；字段状态行 11px 按「有效 `--comment` 对勾 / 无效 `--error` 警告 / 留空 `--muted` 纯文本」区分。

### Don't:
- **Don't** 给工作区面板加投影、卡片层叠、渐变或玻璃拟态；投影只属于模态浮层。
- **Don't** 引入系统自带以外的 Web 字体、新图标库或装饰性插画（产品 Logo 除外）。
- **Don't** 使用超过 5px 的圆角或胶囊按钮；标签、面板、树行与对话框保持直角。
- **Don't** 用阴影、放大或高饱和色块表达选中——用 accent 内标尺（2–3px）与 `--selection` 底色。
- **Don't** 新增 `--canvas` / `--panel` / `--chrome` / `--rail` 之外的布景底色，也不要把语法色（`--purple` / `--blue` / `--number` 等）当作 UI 主题色。
- **Don't** 添加过渡动画或缓动曲线；全界面唯一的持续动效是索引与校验中的旋转指示。
