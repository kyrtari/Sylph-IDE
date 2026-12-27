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
| 任务调度 | 任务编号、不可变配置快照、退出码、产物记录 | 同一工程只运行一条 IDE 构建或烧录任务链，串口和交互终端独立 |
| 系统适配器 | 进程、管道、串口、PTY 句柄 | 阻塞读写离开 UI 线程，退出时回收句柄，测试时可换成模拟实现 |

一个文档只保留一份正在编辑的模型。击键不触发全文跨进程传输。保存时传入内容快照和原磁盘版本，冲突时提供重新加载或另存。写入失败保留脏标记。写入完成后若又发生输入，最新内容仍显示未保存。首版支持 UTF-8、有无 BOM、LF 和 CRLF。非支持编码、混合换行或二进制文件先只读并说明原因。

<a id="environment"></a>

## 2. 本机环境与源码目录

在「设置 → Zephyr 环境」中创建命名环境，工程的构建配置按标识引用。各项均支持粘贴路径、浏览文件夹和恢复自动查找。可以只指定一项，也可以指定全部。允许跨盘、空格和中文路径。配置保存在本机应用数据目录，重启恢复。Sylph 不要求固定目录、重新下载、复制或迁移已有文件。

| 独立配置项 | 可选位置与解析方式 |
| --- | --- |
| west 工作区 | 含 `.west/config` 的根目录。与应用工程分开选择 |
| Zephyr 源码 | 已有源码树根目录，用 `VERSION`、`include/zephyr` 等识别。为源码检索和构建提供同一份源码路径 |
| Zephyr SDK | 具体 SDK 版本目录。若选择包含多个版本的父目录，列出候选供选择 |
| Python 与 west | 可选虚拟环境根或 Scripts 目录，分别解析 `python.exe` 和 `west.exe`。支持单独指定各自的目录或文件，检查环境是否匹配 |
| CMake、Ninja、STM32CubeProgrammer | 每项可选安装根、bin 目录或对应的 exe。按工具分别解析 `cmake.exe`、`ninja.exe`、`STM32_Programmer_CLI.exe`，不要求同目录或加入系统 PATH |

### 模块边界与数据流

1. **环境配置** 保存用户填写的原始值和自动或手动模式。手动项优先，失效时显示具体原因并保留输入，禁止回退到 PATH 同名程序。自动项才参考环境变量、PATH、工程上级的 `.west` 及历史缓存。显示候选来源、最终绝对路径、版本和可用状态。修改后可逐项重新检测。
2. **路径解析** 按工具拆分定位和校验逻辑。先做静态文件检查，工程受信任后才执行探测。用 `west topdir`、`west help build`、`west help flash` 和 [west boards](https://docs.zephyrproject.org/latest/develop/west/zephyr-cmds.html)核对工作区、扩展与板卡。工作区和源码不匹配时指出两个路径，保留独立浏览能力。缺少烧录工具仅阻止 Flash。
3. **源码检索** 只依赖用户授权的源码根。首版将其作为独立只读目录，按需展开，支持按文件名和内容搜索、打开结果并定位行号。无 SDK、west、有效构建或 clangd 时也可用。规范化路径，阻止目录联接越界。切换源码根时取消旧查询，丢弃过期结果，旧标签保留原路径标识。语义跳转留待 clangd。
4. **进程环境** 根据已解析路径生成带版本的不可变快照。探测、列板、Build、Flash 和新终端复用该快照。直接启动的工具用绝对路径，间接调用的工具在子进程 PATH 中优先解析，并核验同名冲突。按所选环境设置 `VIRTUAL_ENV`、[ZEPHYR_BASE](https://docs.zephyrproject.org/west/latest/troubleshooting.html) 和 [ZEPHYR_SDK_INSTALL_DIR](https://docs.zephyrproject.org/latest/develop/toolchains/zephyr_sdk.html)。不修改全局环境。已有终端保留原环境并标注名称。
5. **工程配置** 管理名称、环境引用、应用目录、完整板目标和构建目录，支持新增、复制、修改、切换和删除。删除配置不删除文件。更换路径时使相关探测缓存和旧烧录资格失效。构建前检查已有缓存，构建后以 `CMakeCache.txt` 的 `ZEPHYR_BASE`、`ZEPHYR_SDK_INSTALL_DIR`、`WEST_PYTHON`、`CMAKE_COMMAND` 和 [CMAKE_MAKE_PROGRAM](https://cmake.org/cmake/help/latest/variable/CMAKE_MAKE_PROGRAM.html) 等核对实际路径。发现冲突提示改用新构建目录，禁止混用。

**MiniECU 示例**　工程根下的 `firmware/ecu_a` 使用板名 `nucleo_g474re`，生成目标为 `nucleo_g474re/stm32g474xx`。Zephyr 工作区在工程外，源码和 SDK 分开设置。测试使用[验收副本](03-acceptance.md)，示例路径不作为产品默认值。

## 3. 从编辑到烧录

- **Build** 先处理未保存文档，用户可保存全部或取消。冻结配置，检查目录，再以独立可执行文件和参数数组启动 `west build`。不拼接 shell 字符串，不将任务发进用户的交互终端。
- **目录保护** 拒绝占用工程根、源码目录或非空未知目录。缓存中的板卡、应用、源码或工具路径与当前配置冲突时提示另选空目录。已有缓存不明时同样处理。首版禁用自动 pristine，避免清除用户目录。[west 的目录与清理规则](https://docs.zephyrproject.org/latest/develop/west/build-flash-debug.html)说明了复用目录的风险。
- **Flash** 一次点击先执行同一套增量 Build。仅在成功退出、配置一致、目标产物存在且未变化时继续。若构建期间再次编辑、配置变化、检测到外部写入或任务取消，阻止进入烧录并提示重试。上一次成功记录不能代替本轮结果。
- **产物核对** 记录任务编号、配置版本、工作目录、实际参数、板目标、runner 和镜像摘要。当前 MiniECU 的 SWD 配置没有指定 ELF 或下载地址，本机 `stm32cubeprogrammer.py` 会选择 HEX，因此同时检查 `zephyr.elf` 和实际烧录的 `zephyr.hex`。不能仅检查 ELF 或根据时间戳认定成功。其他 runner 的产物选择另行验证。
- **避免二次构建** 在确认当前 `west flash --help` 支持后使用 `--no-rebuild`，把显式 Build 的结果交给同一目录的 runner。本机 `run_common.py` 的 `--rebuild` 使用布尔双向选项。若没有该能力，首版提示不兼容，不静默改用可能重建的命令。
- **取消与恢复** Build 可取消并回收进程树，确认退出后才解锁目录。烧录已开始写入时禁用普通取消，关闭窗口提示等待。异常断连或执行结果不明时提示检查板卡，不自动重试。烧录工具成功退出后显示“烧录成功，待串口验证”。串口内容由验收人员核对。
- **并发边界** IDE 管理的任务独占构建目录。独立终端和外部工具仍可能写入，烧录前复核配置及镜像摘要。首版实板验收限定单探针，避免对未知设备写入。

## 4. 数据流与故障隔离

[Tauri 权限配置](https://v2.tauri.app/security/capabilities/)限制窗口可调用的能力。Rust 端再次校验工程、规范化路径、目录联接目标和会话归属。仅用户主动启动的交互终端允许自由输入 shell 命令。工程未受信任时禁用工具执行和终端，仍可阅读文本。

| 通道 | 输入输出和生命周期 |
| --- | --- |
| 构建日志 | 并发排空 stdout 和 stderr，保留流标识、接收序号及原始记录。按批发送，界面有界滚动，超出窗口可查本轮日志。解析含 Windows 盘符及空格的 GCC 路径，无法解析的行保留原文 |
| 内置终端 | PTY 双向字节流，处理尺寸变化、中断和退出。正常关闭时释放 shell 和 PTY。构建任务不会因终端被关闭而中止 |
| 串口监视器 | 独立枚举、选端口和串口参数，支持连接、断开、清屏及导出。按块解码，记录连接时间和丢失计数，热拔插后明确断开，禁止悄悄切换到另一块板 |

使用[有序 Channel](https://v2.tauri.app/develop/calling-frontend/)传递高频内容，按任务或会话编号区分来源。队列有界，消费者跟不上时优先落盘、合并刷新并显示截断信息。控制消息和最终状态单独处理，日志排空后结束任务。盘满或写入失败必须标记证据不完整。日志和串口文本按数据展示，不能触发自动执行。
