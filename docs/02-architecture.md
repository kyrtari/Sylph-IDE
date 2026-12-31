# Windows 首版架构

[首页](../README.md) · [技术栈与性能原则](01-technology.md) · [验收计划](03-acceptance.md)

## 1. 模块与数据所有权

单窗口、单活动工程、多个命名构建配置。Rust 核心不依赖 Svelte、Monaco 或 Tauri 类型，直接对接可替换的文件、进程、PTY 和串口接口。先按模块划分，在有独立部署需求前不引入常驻后台服务。

```mermaid
flowchart TB
    UI["Svelte 工作台 · 工程树 · 配置 · 状态栏"]
    EDIT["编辑器适配器 · Monaco"]
    TERM["终端视图 · xterm.js"]
    OUT["构建日志 · 串口监视器"]
    IPC["Tauri 命令与独立数据通道"]
    CORE["Rust 核心 · 工程会话 · 配置快照 · 任务调度"]
    FS["文件与变更检测"]
    ENV["路径解析与环境校验"]
    SRC["Zephyr 源码浏览与检索"]
    PROC["构建与烧录进程"]
    PORT["串口线程"]
    PTY["交互式 PTY"]
    UI --- EDIT
    UI --- TERM
    UI --- OUT
    UI <-->|请求与结果| IPC
    IPC -->|按会话分流| OUT
    TERM <--> IPC
    IPC <--> CORE
    CORE --- FS
    CORE --- ENV
    CORE --- SRC
    CORE --- PROC
    CORE --- PORT
    CORE --- PTY
    PROC --> WEST["west → CMake / Ninja / runner"]
    PTY --> PS["PowerShell"]
    PORT --> COM["ST-LINK 虚拟串口"]
```

| 模块 | 权威状态 | 关键约束 |
| --- | --- | --- |
| 工作台 | 活动标签、布局、用户选择 | 展示后端返回的实际路径和任务结果，不根据日志颜色推断成功 |
| 编辑器适配器 | 未保存文本、撤销栈、光标与滚动位置 | 按规范化文件 URI 去重。只暴露打开、切换、取快照、显示诊断、跳转和释放等必要接口 |
| 文件服务 | 磁盘内容版本、编码、换行、外部变动 | 文件树按需展开。默认不递归索引 build、.git、.venv 或整个 Zephyr 源码树 |
| 工程会话 | 工程根、环境、构建配置和配置版本 | 本机绝对路径与状态存在应用数据目录，按工程隔离，不强制向 MiniECU 写项目配置 |
| [任务调度](../src-tauri/src/tasks.rs) | 任务编号、不可变配置快照、退出码、产物记录 | 同一工程只运行一条 IDE 构建或烧录任务链。环境探测前分配编号，按编号取消，结果返回后释放。Windows 通过 [Job Object](../src-tauri/src/job.rs) 回收进程树 |
| 系统适配器 | 进程、管道、串口、PTY 句柄 | 阻塞读写离开 UI 线程，退出时回收句柄，测试时可换成模拟实现 |

一个文档只保留一份正在编辑的模型。击键不触发全文跨进程传输。保存时传入内容快照和原磁盘版本，冲突时提供重新加载或另存。写入失败保留脏标记。写入完成后若又发生输入，最新内容仍显示未保存。首版支持 UTF-8、有无 BOM、LF 和 CRLF。非支持编码、混合换行或二进制文件先只读并说明原因。

P3 单文件打开上限为 32 MiB。删除需确认，仅限工程内的文件或空目录。磁盘检索按相对路径或内容匹配，忽略大小写，分批返回最多 300 条结果。内容检索只读取不超过 8 MiB 的 UTF-8 文本。检索不跟随链接，跳过 `.git`、`.west`、`.venv`、`build`、`target`、`node_modules`、`.cache` 和 `__pycache__`。

### 工作台交互与工程会话

- 文件树和搜索结果共用一个斜体预览标签。单击新文件原位替换预览，双击文件或标签、依次按 `Ctrl+K`、`Enter` 或首次编辑都会保留标签。撤销至初始版本时清除修改圆点，保留状态不变。关闭有修改的标签时单独确认，退出窗口时一次列出所有未保存文件。
- 全局设置从活动栏底部的齿轮打开。Zephyr 工作台集中放置环境和构建配置，工作区和 SDK 只显示状态。顶栏集中放置板目标、构建配置切换、构建与烧录操作。状态栏两端打开命令面板和运行信息。打开工程统一直接调用系统文件夹选择器（顶栏「未打开工程」、欢迎页「打开工程…」、工程侧栏标题文件夹按钮、命令面板与 `Ctrl+K Ctrl+O` 同一入口），选定即打开，取消不改变当前工程；已打开工程时点击顶栏工程名查看欢迎与最近工程。
- 文件和功能页共用中央标签栏，同一页面或文件只开一个标签。拖动标签或用 `Ctrl+Shift+PageUp / PageDown` 调整显示顺序，保留当前文档、预览状态及撤销记录。关闭活动标签后回到最近使用的标签，关闭后台标签不切换当前内容。输出、终端与串口共用一个面板，可从底部移到右侧。面板移动仅改变布局，不重新创建会话。打开辅助工具时，停靠在右侧的输出回到底部。
- 参照 [VS Code Windows 快捷键](https://code.visualstudio.com/shortcuts/keyboard-shortcuts-windows.pdf)，工具栏、菜单、命令面板与快捷键共用命令。按焦点区分编辑器、表单和终端，中文输入法组词期间不抢键。设置入口统一为 `Ctrl+,`。保留 `Ctrl+Shift+M` 给问题面板、`Ctrl+Shift+H` 给跨文件替换、`Ctrl+I` 给编辑器建议。专注模式改为依次按 `Ctrl+K`、`Z`。
- 正式版首次启动或主动关闭工程后显示欢迎页，提供打开工程、最近工程、示例和快捷键提示。直接退出应用时记录活动工程，下次恢复其文件标签顺序、光标、布局与构建配置。路径失效时回到欢迎页，可重新定位。不自动执行终端命令、构建或烧录。参考 [VS Code 工作区恢复](https://code.visualstudio.com/docs/editing/workspaces/workspaces)。
- 同一窗口只保留一个活动工程。先检查目标目录，再处理未保存文档和运行中的任务。取消切换或目标不可用时保留原工程。成功后按工程隔离会话和输出，释放原工程资源；烧录写入期间等待任务结束。

<a id="tools"></a>

### 右侧开发辅助工具

每次启动右栏均关闭，工程恢复也遵循此规则。`Ctrl+Alt+B` 或顶栏右侧按钮切换右栏。首次打开可多选，之后通过「选择工具」增减，也可在命令面板按名称打开。只在本机记住已选工具，分组独立折叠。中央设置标签不改变右栏状态。

P6 按面板展开状态请求数据。切换工程、修改配置、撤销信任及构建期间清空旧结果。构建结束后，展开的面板重新读取。构建查询复用环境路径解析和 CMake 缓存校验，无需启动 clangd 或执行 west。

| 工具 | 数据来源与用途 |
| --- | --- |
| A · 代码大纲 | 语言服务提供当前文件的符号和跳转位置 |
| B · Zephyr API 参考 | 使用手选的 Zephyr 源码与语言服务查看定义、说明 |
| C · Devicetree 查看器 | 按行筛选 `zephyr.dts` 的节点、属性和别名，保留行号 |
| D · Kconfig 快速查询 | 从 `.config` 筛选配置值和显式未启用项 |
| F · 构建资源分析 | 按 ELF 段估算 Flash、RAM，占用变化以本次会话同配置上次查看的不同镜像为基准 |

<a id="debug"></a>

### 固件调试

- [工作台](../src/workbench/debug.svelte.ts)只在用户请求连接时启动调试。配置沿用构建所选环境，可手选交叉 GDB 文件或工具链目录。端口默认 3333，保存在工作台设置文件中。用户自行启动本机 GDB Server。Sylph 不启动 OpenOCD，不发出下载、烧录或复位命令。连接可能暂停目标，分离后目标可能恢复运行。
- [调试服务](../src-tauri/src/debugger.rs)复核工程信任、构建缓存和构建目录内的 `zephyr/zephyr.elf`。只连接 `127.0.0.1`，禁用 GDB 初始化脚本与自动加载。调试与构建、清理、烧录互斥。切换工程或配置、撤销信任、退出时结束会话，先尝试分离，再回收 GDB 进程树。外部服务器由用户管理。
- [MI 会话](../src-tauri/src/debugger/session.rs)按请求编号匹配回复，异步处理运行与暂停事件。只在暂停时取最多 64 帧和寄存器值，会话内复用寄存器名称。断点按文件和行号在内存中保存，空心表示未绑定。只有当前工程和已关联 Zephyr 源码中的文件可跳转。源码或固件有变动时需重新构建、烧录并核对断点，Sylph 无法自动证明板上固件匹配。

<a id="build-languages"></a>

### CMake 与 Kconfig 编辑

[Monaco 语法规则](../src/editor/buildSyntax.ts)和[补全](../src/editor/buildCompletion.ts)独立于 clangd。输入时自动提示，也可按 `Ctrl+Space`。CMake 支持常用命令、Zephyr 函数、变量和参数。Kconfig 定义使用裸符号，`prj.conf`、`.config` 和板级 `_defconfig` 使用 `CONFIG_` 前缀，修改已有键时保留等号和值。

基础候选来自内置词表和同工程已打开文件。可信工程按需读取当前构建的 CMake 缓存变量名和 `.config`。有 `zephyr/kconfig/sources.txt` 时，[Rust 模块](../src-tauri/src/build_symbols.rs)在后台从清单中读取工程和已关联 Zephyr 源码内的定义，最多 8192 条路径、24 MiB 文本。结果仅在内存中保留，切换构建配置或撤销信任即失效。补全不执行脚本，不求解 Kconfig 依赖，候选能否启用以实际构建为准。

### C/C++ 语言服务

信任工程后，首次打开常规 C/C++ 文件时按已保存的构建配置选择环境。Rust 校验构建缓存与 `compile_commands.json` 工作目录，只在缓存副本中过滤 clangd 19 不识别的三个 GCC 参数。仅启动手选的 clangd，禁用外部配置。切换配置、关闭最后一个相关标签、撤销信任和退出时停止服务。

[工作台](../src/workbench/intelligence.svelte.ts)管理 [clangd 进程](../src-tauri/src/clangd.rs)的生命周期。[Monaco 适配器](../src/editor/monaco.ts)通过 [LSP](../src/services/language.ts) 同步未保存内容，正常编辑增量发送，撤销、重做及重置时重新同步全文。诊断按文档版本核对。定义与引用只打开工程和当前环境关联的源码，Zephyr 源码只读。未配置工具、缺少编译数据库或服务异常时保留文本编辑和搜索。

<a id="background-index"></a>

### Sylph Sense 后台索引与编辑器菜单

- 默认开启全量后台索引。沿用工程信任、手选 clangd 和构建校验条件，仅为当前工程的活动配置运行一个语言服务。覆盖编译数据库中全部编译单元及其依赖头文件，包括参与构建的 Zephyr 驱动。默认两个工作线程。索引期间仍可编辑和补全。工作台设置提供单一开关，关闭后保留已打开文件的语义功能。
- 底栏以 clangd 的 `window/workDoneProgress/create` 和 `$/progress` 为准。当前会话收到索引 begin 时显示环形动画与「Sylph Sense · 正在索引」，收到同一令牌的 end 后显示对勾与「Sylph Sense · 索引就绪」。英文提示分别为 `Sylph Sense · Indexing…` 和 `Sylph Sense · Ready`。无进度通知时不推断成功，停用、异常或切换服务时清除旧状态。
- [缓存](#storage)中的 `Sylph-Sense/<摘要>/` 保存兼容编译数据库及 `.cache/clangd/index`。摘要包括规范工程路径、构建配置、环境输入、clangd 修改时间和处理后的编译命令。条件相同时复用数据库和索引，源文件及生成头文件由 clangd 校验更新。配置或命令变更时新建独立索引，旧索引可清理。
- 右击符号后，「转到定义」和「查找引用」与 `F12`、`Shift+F12` 共用导航逻辑。选区内按右击位置导航，普通复制剪切保留选区。服务未就绪时说明原因。菜单及子菜单在工作台主题范围中渲染，深浅主题均使用不透明背景。

<a id="storage"></a>

### 安装目录存储规则（P6.1 起）

Sylph 自管数据统一由[存储模块](../src-tauri/src/storage.rs)解析路径，[缓存模块](../src-tauri/src/cache.rs)核验缓存归属并执行清理。用户明确指定的目录优先，否则以当前可执行文件所在目录为根，安装版和免安装版遵循同一规则。启动快捷方式的工作目录、当前工程和盘符均不决定默认位置。

| 用途 | 示例安装根为 `D:\Softwares\sylph` |
| --- | --- |
| 构建、烧录及后续应用日志 | `D:\Softwares\sylph\log` |
| clangd 索引、WebView2 用户数据及其他可重建缓存 | `D:\Softwares\sylph\roming` 下按用途分目录。目录名固定为 `roming` |
| 用户配置、工程配置及会话状态 | `D:\Softwares\sylph\.sylph` 下保存可读的 UTF-8 JSON 配置文件。目录名固定为 `.sylph`，与安装目录下的 `log`、`roming` 并列，不在用户工程中创建 |

- `.sylph` 是持久配置的唯一权威来源，由 Rust 配置存储接口统一读写；UI 加载并保存配置，不再以 WebView2 的 `localStorage` 作为正式配置来源。保存外观与编辑器偏好、命名 Zephyr 环境及工具路径、各工程构建配置、最近工程和编辑会话、可信工程、右栏工具及自定日志/缓存路径。统一写入 `.sylph/settings.json`，包含版本字段，使用同目录临时文件原子替换。关闭前等待写入完成。损坏、外部改动或无法写入时提示，保留原文件。
- 仅在配置文件不存在时，通过隐藏的旧 WebView2 窗口读取旧版设置，再用新目录启动工作台。保留旧数据，导入失败提示重新配置。首次迁移需重新信任工程，此后记录绑定本机、用户配置目录和程序位置，工程路径经规范化核对。开发版使用独立的可执行目录，桌面测试通过 `SYLPH_TEST_ROOT` 指定隔离根。
- 在工作台设置中单独选择日志与缓存目录、查看占用或恢复默认。日志下次任务生效。切换缓存时重启语言服务，WebView2 在重启 IDE 后使用新目录。清理时只删除归属标识及路径核验通过的编译数据库和索引分片。仅当 WebView2 正在使用当前目录下的自管配置时，才请求清理浏览数据。已打开的工程可触发重建。
- 安装及首次使用时检查可写性。不可写或自选目录失效时显示失败路径和原因，引导选择可写位置，不静默改用 C 盘、用户目录或临时目录。升级保留 `.sylph` 和已有自选路径；除上述一次性配置迁移外，旧日志、缓存不自动搬迁或删除。
- WebView2 在缓存下使用 `Sylph-WebView2`。仅对子进程 clangd 设置临时目录和本地缓存环境变量。Windows、WebView2 运行时更新、外部工具自管数据不受 Sylph 保证。工具链、源码、工程构建目录和手动导出继续由用户选择。

<a id="environment"></a>

## 2. 本机环境与源码目录

在左侧工作台打开「Zephyr 环境」中央标签，创建命名环境。首版只手动选择已有工具，允许分项填写、跨盘、空格和中文路径。P3–P6 将路径、最近 10 个工程及各工程的标签位置保存在当前 WebView2 配置的本机存储中。P6.1 起迁移至[安装目录 `.sylph` 配置文件](#storage)，不写入工程；开发、测试与发布版使用独立存储。首个稳定版发布后再规划可选下载和安装。

静态校验只读取文件和目录结构。信任工程后才执行版本、west 扩展、工作区与板卡探测。Python、west 仅在对应字段留空时从所选虚拟环境补全。以下流程包含后续阶段目标。

| 独立配置项 | 可选位置与解析方式 |
| --- | --- |
| west 工作区 | 含 `.west/config` 的根目录。与应用工程分开选择 |
| Zephyr 源码 | 已有源码树根目录，用 `VERSION`、`include/zephyr` 等识别。为源码检索和构建提供同一份源码路径 |
| Zephyr SDK | 具体 SDK 版本目录。若选择包含多个版本的父目录，列出候选供选择 |
| Python 与 west | 可选虚拟环境根或 Scripts 目录，分别解析 `python.exe` 和 `west.exe`。支持单独指定各自的目录或文件，检查环境是否匹配 |
| CMake、Ninja、STM32CubeProgrammer | 每项可选安装根、bin 目录或对应的 exe。按工具分别解析 `cmake.exe`、`ninja.exe`、`STM32_Programmer_CLI.exe`，不要求同目录或加入系统 PATH |
| clangd（可选） | 手选安装根、bin 目录或 `clangd.exe`。留空关闭语义功能，不影响构建和烧录 |

**自动探测（只读建议）** 「自动探测」只读文件系统与环境变量，不启动任何工具、不要求工程信任，也不自动保存。环境变量以进程值为准；Windows 上进程缺少的键再由 `HKCU\Environment` 与 `HKLM\...\Session Manager\Environment` 补缺（`REG_EXPAND_SZ` 展开 `%VAR%`），`PATH` 只用进程值；其它平台只读进程环境。建议来源按优先级排列：当前工程向上找到的 `.west/config` 与环境变量（`ZEPHYR_BASE`、`ZEPHYR_SDK_INSTALL_DIR`、`VIRTUAL_ENV`、`STM32_PRG_PATH`、`PATH`）→ 配对推导（工作区 manifest 指向的源码、虚拟环境中的 `python.exe` / `west.exe`、SDK `gnu/` 下的交叉 GDB）→ 少量常见安装位置与 `zephyr-sdk-*` 目录 → 已有环境。每条建议先经过静态解析，只填空白字段并标注来源，其它候选可点选替换；`python` 与 `west` 只由选定的虚拟环境推导，不从 `PATH` 取，虚拟环境缺失或其中没有对应可执行文件时留空并说明原因。工作区与 `ZEPHYR_BASE` 指向不一致时两个候选都会列出。探测核心只接收环境变量快照，便于在不依赖本机工具链的夹具上测试。

### 模块边界与数据流

1. **环境配置** 保存手选路径，只在指定位置及其约定子目录内解析工具。未填项保持未配置，按功能提示缺失项。失效时显示原因并保留输入，不擅自改用 PATH、缓存或其他安装。显示实际路径、版本和可用状态，修改后可逐项重新校验。「自动探测」只提供待确认的建议值，不改变已填路径与已保存环境。环境可新建、修改与删除：删除入口是左栏标题旁的幽灵图标按钮，点击后二次确认；删除当前环境时切到剩余的第一个环境，没有剩余时清空当前环境并解除源码关联，引用它的构建配置需重新选择环境。
2. **路径解析** 按工具拆分定位和校验逻辑。先做静态文件检查，工程受信任后才执行探测。用 `west topdir`、`west help build`、`west flash --help` 和 [west boards](https://docs.zephyrproject.org/latest/develop/west/zephyr-cmds.html)核对工作区、扩展与板卡。工作区和源码不匹配时指出两个路径，保留独立浏览能力。缺少烧录工具仅阻止 Flash。
3. **源码检索** 只依赖用户授权的源码根。首版将其作为独立只读目录，按需展开，支持按文件名和内容搜索、打开结果并定位行号。无 SDK、west、有效构建或 clangd 时也可用。规范化路径，阻止目录联接越界。切换源码根时取消旧查询，丢弃过期结果，旧标签保留原路径标识。
4. **进程环境** 根据已解析路径生成带版本的不可变快照。探测、列板、Build、Flash 和新终端复用该快照。直接启动的工具用绝对路径，间接调用的工具在子进程 PATH 中优先解析。已选 Python 或由虚拟环境解析时，不提示系统另有 Python，实际解析冲突或路径失效仍会阻断。按所选环境设置 `VIRTUAL_ENV`、[ZEPHYR_BASE](https://docs.zephyrproject.org/west/latest/troubleshooting.html) 和 [ZEPHYR_SDK_INSTALL_DIR](https://docs.zephyrproject.org/latest/develop/toolchains/zephyr_sdk.html)。不修改全局环境。已有终端保留原环境并标注名称。
5. **工程配置** 管理名称、环境引用、应用目录、完整板目标和构建目录，支持新增、复制、修改、切换和删除。删除配置不删除文件。更换路径时使相关探测缓存和旧烧录资格失效。构建前检查已有缓存，构建后以 `CMakeCache.txt` 的 `ZEPHYR_BASE`、`ZEPHYR_SDK_INSTALL_DIR`、`WEST_PYTHON`、`CMAKE_COMMAND` 和 [CMAKE_MAKE_PROGRAM](https://cmake.org/cmake/help/latest/variable/CMAKE_MAKE_PROGRAM.html) 等核对实际路径。发现冲突提示改用新构建目录，禁止混用。首次配置和 Pristine 显式传入 Ninja 的绝对路径。构建前后核验应用根、缓存实际目录、West 工作区和工具路径，并以生成的 `CONFIG_BOARD_TARGET` 核对完整板目标。

   可选「构建参数」包括额外配置文件（`EXTRA_CONF_FILE`）、DTC overlay（`EXTRA_DTC_OVERLAY_FILE`）和额外 `-D` 参数。三类参数都在 Rust 侧校验：文件必须相对应用目录、位于应用目录内、扩展名分别为 `.conf` / `.overlay`、不带空白且为普通文件（拒绝链接与 `..`）；额外参数只接受 `-DCONFIG_<名称>=<值>` 白名单，名称仅大写字母、数字和下划线且不可重复，值不含空白，最多 32 项。解析结果以 `west build ... -- <CMake 参数>` 传入，写入任务记录与实际命令，并随配置进入烧录凭据；缓存校验同时核对 `CMakeCache.txt` 中的 `EXTRA_CONF_FILE`、`EXTRA_DTC_OVERLAY_FILE` 与 Zephyr 保留的 `CLI_CONFIG_*`（由 `-DCONFIG_*` 存活后写入）是否与当前配置一致，缓存缺失、值不同、未生效或残留未配置的 `CLI_CONFIG_*` 时阻断并提示换用新构建目录。

**MiniECU 示例**　工程根下的 `firmware/ecu_a` 使用板名 `nucleo_g474re`，生成目标为 `nucleo_g474re/stm32g474xx`。Zephyr 工作区在工程外，源码和 SDK 分开设置。测试使用[验收副本](03-acceptance.md)，示例路径不作为产品默认值。

## 3. 从编辑到烧录

- **Build** [工作台](../src/workbench/build.svelte.ts)先处理未保存文档，用户可保存全部或取消。冻结配置，核对[环境](../src-tauri/src/environment.rs)和[构建目录](../src-tauri/src/build.rs)，再以独立可执行文件和参数数组启动 `west build`。不拼接 shell 字符串，不将任务发进用户的交互终端。构建参数以 `-- -DEXTRA_CONF_FILE=... -DEXTRA_DTC_OVERLAY_FILE=... -DCONFIG_*=...` 传入，Clean 不带参数。
- **目录保护** 拒绝占用工程根、源码目录或非空未知目录。缓存中的板卡、应用、源码或工具路径与当前配置冲突时提示另选空目录。已有缓存不明时同样处理。首版禁用自动 pristine，避免清除用户目录。[west 的目录与清理规则](https://docs.zephyrproject.org/latest/develop/west/build-flash-debug.html)说明了复用目录的风险。
- **镜像一致性** 当前仅对 ARM 小端 ELF32 和 Intel HEX 进行烧录前核验。校验 HEX 记录、校验和与结束标志，并按 ELF 的物理加载地址逐段核对数据。`runners.yaml` 必须声明默认 runner 及对应镜像名。仅 `stm32cubeprogrammer` 进入当前支持范围。结果只代表该次构建，调用 runner 前重新核验。
- **Flash** 顶栏与命令面板共用同一条任务链。先执行增量 Build，显示板目标与 [HEX 摘要](../src-tauri/src/image.rs)，用户确认后由[烧录模块](../src-tauri/src/flash.rs)消费本轮一次性构建凭据。仅在成功退出、配置一致、目标产物存在且未变化时继续。若构建期间再次编辑、配置变化、检测到外部写入或任务取消，阻止进入烧录并提示重试。禁止复用历史 `flash_ready`。
- **产物核对** 记录任务编号、配置版本（含额外配置文件、overlay 与 `-DCONFIG_*` 参数）、工作目录、实际参数、板目标、runner 和镜像摘要。当前 MiniECU 的 SWD 配置没有指定 ELF 或下载地址，本机 `stm32cubeprogrammer.py` 会选择 HEX，因此同时检查 `zephyr.elf` 和实际烧录的 `zephyr.hex`。不能仅检查 ELF 或根据时间戳认定成功。其他 runner 的产物选择另行验证。
- **写入前复核** 本轮任务监听工程和 Zephyr 源码变动，忽略当前构建输出与常规缓存。核对 ELF、HEX、CMake 缓存、`.config`、runner 配置、west 及烧录器文件摘要。Windows 以共享只读句柄保护镜像和配置，直至 runner 退出。当前拒绝多镜像和非标准下载选项。
- **避免二次构建** 在确认当前 `west flash --help` 支持后使用 `--no-rebuild`，通过 `-r stm32cubeprogrammer -- --cli <手选绝对路径>` 把显式 Build 的结果交给同一目录的 runner。本机 `run_common.py` 的 `--rebuild` 使用布尔双向选项。若没有该能力，首版提示不兼容，不静默改用可能重建的命令。
- **取消与恢复** 构建任务从环境探测开始接受取消，回收进程树后解锁目录。首次失败或取消且缺少 `CMakeCache.txt` 或 `build.ninja` 时，仅把本轮新建的目录改名保留为 `<目录名>.incomplete-<时间戳>`，原路径可重试。现有目录和无法确认归属的文件保持原样。烧录已开始写入时禁用普通取消，关闭窗口提示等待。异常断连或执行结果不明时提示检查板卡，不自动重试。烧录工具成功退出后显示“烧录成功，待串口验证”。串口内容由验收人员核对。
- **并发边界** IDE 管理的任务独占构建目录。独立终端和外部工具仍可能写入，烧录前复核配置及镜像摘要。首版实板验收限定单探针，避免对未知设备写入。

## 4. 数据流与故障隔离

[Tauri 权限配置](https://v2.tauri.app/security/capabilities/)限制窗口可调用的能力。Rust 端再次校验工程、规范化路径、目录联接目标和会话归属。仅用户主动启动的交互终端允许自由输入 shell 命令。工程未受信任时禁用工具执行和终端，仍可阅读文本。

| 通道 | 输入输出和生命周期 |
| --- | --- |
| 构建日志 | 并发排空 stdout 和 stderr，保留流标识、接收序号及原始记录。按批发送，界面有界滚动，超出窗口可按 512 KiB 分页查看本轮日志，界面缓冲截断不会停止落盘。解析含 Windows 盘符及空格的 GCC 路径，无法解析的行保留原文 |
| 日志目录 | 默认位置见[安装目录存储规则](#storage)。[工作台设置](../src/workbench/LogSettings.svelte)可改为可写的绝对路径，[日志模块](../src-tauri/src/task_logs.rs)在任务开始时固定编译与烧录两份日志路径。禁止放入当前构建输出目录。历史记录按原路径读取，不自动移动或删除 |
| 内置终端 | xterm.js 按需加载，PowerShell 通过 portable-pty 启动。会话保留启动时的快照和工程目录，处理缩放、Ctrl+C、显式退出。终端与构建任务独立 |
| 串口监视器 | 手动枚举、连接与断开，UTF-8 流式解码，40 ms 合并显示。滚动区显示最近 64,000 个字符，导出缓冲保留最近约 100 万字符，显示截断计数。断连不自动重试或切换端口 |

使用[有序 Channel](https://v2.tauri.app/develop/calling-frontend/)传递高频内容，按任务或会话编号区分来源。[终端与串口](../src-tauri/src/sessions.rs)按会话编号隔离输入和关闭请求，[前端通道](../src/services/sessions.ts)在移动面板时保持连接。队列有界，消费者跟不上时优先落盘、合并刷新并显示截断信息。控制消息和最终状态单独处理，日志排空后结束任务。盘满或写入失败必须标记证据不完整。日志和串口文本按数据展示，不能触发自动执行。
