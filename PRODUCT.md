# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

主要用户是在 Windows x64 上开发 Zephyr RTOS 固件的嵌入式工程师（个人或小团队），手头已有 west 工作区、Zephyr SDK、Python 虚拟环境、交叉工具链和开发板。日常是单人闭环：改代码 → 构建 → 在日志里点报错跳回现场 → 核对后烧录 → 用串口或 GDB 观察结果；也常在不配环境的情况下翻读 Zephyr 源码，或用内置示例 `hello_sylph` 体验编辑与补全。

## Product Purpose

Sylph（风之精灵，呼应 Zephyr 的西风）是一款为 Zephyr RTOS 而生的独立轻量级桌面 IDE：把写代码、编译、烧录、看串口、打断点收拢在同一个窗口里，让 Zephyr 开发「轻得像一阵风」。成功意味着：无需安装 VS Code 或拼装插件，也不必改变现有工程与工具链，就能走通「改一行代码 → 构建 → 烧录 → 串口看到变化」的实板闭环，同时安装体积与界面保持轻快。

## Positioning

不绑架工程与工具链的独立 Zephyr 工作台：

- 原位复用用户已有的 west 工作区、Zephyr 源码、SDK、venv 与工具路径；不迁移源码或构建目录，不改系统 PATH，不擅自联网下载工具链。
- 多套命名环境以不可变快照随工程切换，构建前核对 `CMakeCache.txt` 与当前环境是否冲突。
- 内建对 Zephyr 工件的理解：Kconfig / `prj.conf` 与 CMake 的高亮补全（不依赖 clangd）、`.config` 快速查询、`zephyr.dts` 查看器、ELF 资源分析、clangd 驱动的 Sylph Sense 后台索引。
- 把防呆做成硬闸：编译失败不碰旧固件；代码或配置变动后烧录凭据失效；烧录前核对板目标、镜像与 SHA-256 并由用户确认。
- 安装包约 3.93 MiB、免安装 ZIP 约 4.91 MiB，复用系统 WebView2，Monaco、终端与 PTY 按需加载。

## Operating Context

- Windows x64 桌面应用（Tauri 2 + WebView2），单窗口一次打开一个工程；深浅双主题，默认深色。
- 典型流程：欢迎页打开工程（直接选择文件夹）→ 确认信任 → 配置「Zephyr 环境」（可点「自动探测」只读扫描本机工具填入空白项，或逐项手选；环境可带确认删除）→ 新建「构建配置」（环境、板目标、应用目录、构建目录，可选额外配置文件 / DTC overlay / `-DCONFIG_*` 参数）→ 增量构建 / Clean / Pristine / Stop → 烧录确认 → 串口、终端或调试（本机 GDB Server + 交叉 GDB）→ 构建资源、Kconfig、Devicetree、代码大纲、Zephyr API 参考等辅助工具。
- 键位沿用 VS Code 习惯：`Ctrl+P`、`Ctrl+Shift+P`、`Ctrl+Shift+F`、`Ctrl+B`、`Ctrl+J`、`Ctrl+,`、`Ctrl+K Z` 专注模式、`F5/F9/F10/F11`、`F12/Shift+F12` 等；中文输入法组词时不抢键。
- 数据位置：默认跟随程序目录，`.sylph` 放设置、`log` 放日志、`roming` 放缓存；用户显式设置的日志/缓存路径优先，不静默回退到系统盘。
- 界面字体为系统自带的 Segoe UI / Microsoft YaHei UI 与等宽 Cascadia Mono / Consolas；日志、路径、寄存器、命令均以等宽文本呈现。
- 无开发板时可使用内置示例 `hello_sylph`，示例修改仅存在内存中，不写入磁盘；调试需用户自行启动本机 GDB Server。

## Capabilities and Constraints

- 已交付能力（v0.4.0）：工程树与多标签编辑（Monaco：多光标、查找替换、标签拖动排序、独立撤销栈、大文件简化模式）、全工程/源码搜索与文件名搜索、命令面板、内置 PowerShell 终端（PTY，`Ctrl+J` 收起不中断）、串口监视器（UTF-8 流式解码、发送与行尾、跟随滚动、清屏、日志导出）、构建任务与日志（GCC 诊断可点击跳转）、构建配置（额外配置文件、DTC overlay 与 `-DCONFIG_*` 参数白名单）与环境管理（自动探测、来源标注、带确认的删除）、烧录核对与确认、GDB 调试面板（断点、单步、调用栈、寄存器）、开发辅助工具坞（代码大纲、Zephyr API 参考、Devicetree 查看器、Kconfig 快速查询、构建资源分析）、Sylph Sense 后台索引状态、工作台设置、运行信息、信任/未保存/覆盖写入等模态确认。
- 技术约束：Tauri 2 + Rust + Svelte 5 + TypeScript + Vite + Monaco Editor + xterm.js；技术栈已定，未经用户决定不更换。UI 只处理交互，Tauri 命令只做参数校验与转发，业务逻辑留在 Rust 模块。
- 安全与防呆约束：禁止自动烧录或复位；编译失败不碰旧固件；代码/配置变动后烧录凭据失效；构建参数仅接受白名单内的 `-DCONFIG_*` 与应用目录内的 `.conf` / `.overlay` 文件，并与 CMake 缓存核对；自动探测只读环境变量、注册表补缺、工程目录与常见位置，不启动外部工具、不自动保存、不覆盖已填值，Python 与 west 只从虚拟环境推导，虚拟环境缺失时留空；删除环境需二次确认；打开工程直接调用系统文件夹选择器，取消不改变当前工程；默认不启用自动 `--pristine`、不复用来源不明的非空目录；首次构建失败或取消留下的不完整新目录改名保留；任务日志与串口数据只当文本展示，不作为命令执行；关闭窗口与撤销信任均有确认。
- 已知边界：一个窗口一个工程（`Ctrl+R` 切换最近工程）；烧录仅支持 STM32CubeProgrammer 标准 SWD 配置；调试只连接本机 GDB Server，MiniECU 实板调试待验证；Kconfig 补全只帮助找名字，不保证依赖满足或选项启用；构建资源占用为 ELF 估算值。
- 术语（界面中文为准）：工程、构建配置、Zephyr 环境、Zephyr 工作台、Zephyr 源码、Sylph Sense、烧录、串口、终端、调试、输出面板、开发辅助工具、专注模式、信任。
- 许可：Apache-2.0，开源仓库 `kyrtari/Sylph-IDE`。

## Brand Commitments

- 名称与标语：Sylph（风之精灵，呼应 Zephyr 的西风）；「Light as air. Close to the metal. / 让 Zephyr 开发，轻得像一阵风。」
- Logo：`assets/sylph.png`，青绿到靛蓝的风带形「S」标记。
- 语气：克制、务实、贴近工程师；中文为主，强调「不绑架、不悄悄、先核对、明确告知」，避免夸大营销语。
- 默认深色主题，同时维护浅色主题；产品名与界面中英文术语沿用现有写法（Zephyr 工作台、Sylph Sense、Pristine 等）。

## Evidence on Hand

- `README.md`：产品定位、特性、快速开始、技术栈与文档索引。
- `assets/workbench-dark.png`、`assets/workbench-light.png`：v0.3.0 之后的深色 / 浅色工作台截图（工程树、main.c 编辑器与右侧串口面板），README 按 `prefers-color-scheme` 切换。
- `assets/environment-dark.png`、`assets/environment-light.png`：自动探测填入 Zephyr 环境并标注来源的深色 / 浅色截图。
- `assets/sylph.png`：产品 Logo。
- `samples/hello_sylph`：内置 Zephyr 示例工程。
- `docs/01-technology.md`、`docs/02-architecture.md`、`docs/03-acceptance.md`、`docs/04-implementation.md`：技术选型与性能原则、架构与存储规则、验收用例与实测记录、当前阶段与路线图。
- 没有真实用户访谈、第三方评测或客户证言；不得编造用户评价、性能对比或兼容性承诺。

## Product Principles

1. **轻是取舍**：复用系统 WebView2，按需加载重型模块，大文件降级保证响应；安装体积与界面都不臃肿。
2. **不绑架用户已有的工程与工具链**：原位复用、显式选择、不迁移不改 PATH；多环境靠快照隔离而非改全局。
3. **实板闭环优先**：写代码、看报错、烧录、看串口/调试在同一条顺手路径上；报错可点可跳，烧录前先核对。
4. **危险动作必须明示、可拦截**：信任、覆盖写入、删除、关闭未保存修改都要确认；不悄悄清目录、不悄悄烧录。
5. **看得见实际用的是哪一份**：工具路径与版本、板目标、镜像摘要、构建配置、环境状态都在界面上可查，避免「写了却没生效」的困惑。

## Accessibility & Inclusion

- 键盘可达是现有验收要求：全局快捷键、焦点管理、对话框 Esc/取消、分隔条方向键调整、命令面板方向键导航；中文输入法组词期间不抢键。
- 深浅两套主题均需清晰可读（验收用例要求在两种主题下核对焦点、选中与菜单对比度）。
- 尚无正式 WCAG 等级约定；正式无障碍标准待定。
