# MVP 验收计划

[首页](../README.md) · [技术栈与性能原则](01-technology.md) · [架构](02-architecture.md)

**用户负责阶段验收。** 从 Windows 桌面启动 Sylph，无需手动激活环境，完成两轮可核对版本的实板验证。命令行仅用作对照和故障定位。功能用例全部必过，性能按下方可接受上限验收。[实施计划](04-implementation.md)列出每阶段要验证的部分。

<a id="desktop"></a>

## P1 桌面工作台

**P1 基线。** 用户截图已确认新版布局和 Rust 版本显示。以下界面与快捷键仅对应 P1，P2 起按 W1–W4 验证新的交互。此阶段无需 MiniECU、串口或开发板。

| 编号 | 操作与预期 |
| --- | --- |
| P1-1 启动 | 首次启动默认浅色，可见活动栏、Zephyr 工作台、只读 main.c、输出与状态栏。标准宽度下右侧显示工作台设置。右下角和输出显示与 `src-tauri/Cargo.toml` 相符的版本 |
| P1-2 布局 | 拖动左右侧栏和输出分隔线，检查中间预览仍可用。按 Ctrl+B、Ctrl+J 收放面板，Ctrl+Shift+M 进入专注模式，Esc 恢复。窄窗口中左右面板可交替打开 |
| P1-2a 示例 | 从应用程序树打开三个文件并切换、关闭标签。Ctrl+Shift+F 搜索 Heartbeat，点击结果定位到对应行。关闭全部标签后按 Ctrl+Shift+H 重新打开示例 |
| P1-2b 设置 | Ctrl+逗号打开设置，更改主题、字号、行号、高亮和换行。检查即时预览，重启确认外观保留，再恢复默认 |
| P1-3 命令 | 按 Ctrl+Shift+P，使用中文输入法搜索“运行信息”，回车打开。清空输出后重新读取版本，确认出现一条带当前时间的 Rust 响应 |
| P1-4 错误提示 | 开发版运行时，在普通浏览器打开本地 Vite 页面 `http://127.0.0.1:1420`。页面应提示无法连接 Rust，桌面窗口仍可读取版本。此项只验证浏览器预览分支 |
| P1-5 发布版 | 关闭开发版，在同一目录执行下方打包命令。首次获取 Rust 依赖和 NSIS 工具可能需要联网。打包成功后断网运行 Release，复核版本、布局与命令 |

```powershell
npm.cmd run tauri -- build
Get-ChildItem -LiteralPath '.\src-tauri\target\release\bundle\nsis' -Filter '*.exe' | Select-Object Name,Length
& '.\src-tauri\target\release\sylph-ide.exe'
```

路径按 Cargo 默认输出目录列出。记录 NSIS 安装包字节数和默认示例打开时的空闲占用，按[性能测量方法](#performance)统计。P1 没有编辑器，暂不判定可编辑时间与键入延迟。反馈窗口截图、核心版本、异常步骤或第一条报错。

## 1. MVP 测试环境与对照

- 固定一台 Windows x64 主机，记录 CPU、内存、Windows、WebView2、Sylph 版本及电源模式。应用使用 Release 包。联网关闭且无需安装 VS Code，预先配好 WebView2、Zephyr 工具链和探针驱动。
- 使用现有 MiniECU 的同一份 ECU A 源码，在工作区之外准备独立验收副本，记录提交号和未提交差异。保留中文注释，排除旧 build 和本机配置。原仓库、原 `build/ecu_a` 均不修改。另一份含空格和中文的路径用于兼容性测试。
- 一块 NUCLEO-G474RE，通过板载 ST-LINK 接入。确认探针和 COM 口归属，记录板卡标识。打开串口使用 **115200、8N1、无流控**，波特率和默认 runner 可查[Zephyr 板卡文档](https://docs.zephyrproject.org/latest/boards/st/nucleo_g474re/doc/index.html)。COM 号现场选择。
- 测试前在验收副本根目录用 PowerShell 做一次命令行基线。下方路径仅为本机示例，复测时按所选环境替换，并让当前 PowerShell 优先使用同一套工具。确认该副本能构建和输出启动日志，保留版本及命令结果。原工程近期含 CAN 初始化，若基线自身出错，单列环境或固件阻塞原因，实板用例仍记为未通过。

```powershell
& 'D:\Zephyr\.venv\Scripts\Activate.ps1'
$env:ZEPHYR_BASE = 'D:\Zephyr\zephyr'
$env:ZEPHYR_SDK_INSTALL_DIR = 'D:\Zephyr\sdk\zephyr-sdk-1.0.1'
$env:Path = 'D:\Tools\mingw64\bin;D:\Tools\STM32CubeProgrammer\bin;' + $env:Path
Get-Command west.exe,python.exe,cmake.exe,ninja.exe,STM32_Programmer_CLI.exe | Select-Object Name,Source
west topdir
west help build
west flash --help
west build -b nucleo_g474re -d build/cli_baseline --pristine=never firmware/ecu_a
```

只有在构建成功、确认连接的是指定测试板并进入实板阶段后，才执行基线烧录。使用当前工具支持的参数。

```powershell
west flash -d build/cli_baseline --no-rebuild -r stm32cubeprogrammer
```

基线结束后退出该 PowerShell，释放串口。从开始菜单或桌面启动 Sylph，避免继承临时配置。IDE 采用单独的 `build/sylph_ecu_a`，预期任务如下。首次构建或 Pristine 还会在应用目录后追加 `-- -DCMAKE_MAKE_PROGRAM:FILEPATH=<选定的 Ninja 绝对路径>`。「烧录」按钮先运行第一条，成功并完成核对后才运行第二条。实际调用使用所选环境内 west 的绝对路径。

```text
west build -b nucleo_g474re -d build/sylph_ecu_a --pristine=never firmware/ecu_a
west flash --no-rebuild -d build/sylph_ecu_a -r stm32cubeprogrammer -- --cli "<手选的 STM32_Programmer_CLI.exe 绝对路径>"
```

## 2. 功能与异常用例

每项记录通过、失败或阻塞，附实际值和证据路径。模拟 runner 的用例核对调用次数和参数，确保失败分支没有对板卡写入。

**P5 无硬件回归。** 在仓库根目录运行 `npm.cmd run tauri -- build --no-bundle`，再分别运行 `node tests/terminal.mjs` 和 `node tests/serial.mjs`。前者用隔离工程和 WebView2 配置启动本机 PowerShell，后者在 Edge 中模拟串口和导出接口，不打开真实设备。另用 `cargo test --manifest-path src-tauri/Cargo.toml --locked` 检查 Rust 的会话隔离、串口读写和 SWD 选项约束。

<a id="p2a"></a>

**P2a 基线为 W1、W2、W2a。** 在仓库根目录执行 `npm.cmd run tauri -- dev`，无需连接开发板。

<a id="p2b"></a>

**P2b 验证 D1 的内存编辑部分。** 已安装 Edge 时，在仓库根目录执行 `npm.cmd run build` 后执行 `npm.cmd run test:editor`。开发服务器路径用 `npm.cmd run test:editor -- --dev` 复测。[自动化用例](../tests/editor.mjs)覆盖按需加载、C 高亮、中文组词模拟、查找替换、多光标、跳行、撤销重做、标签切换、放弃修改与 20 轮开关。Ctrl+S 只提示无法落盘。系统输入法候选窗、真实文件保存与重开另验。

**P2c 增加 W3、W3a。** 上述开发模式测试额外核对 Monaco 实例数并注入临时大文件，样例目录不变。Windows 下执行 `npm.cmd run tauri -- build --no-bundle` 后执行 `npm.cmd run test:window`，在独立 WebView2 配置中验证带修改退出。

<a id="p3"></a>

**P3 验证本地工程和环境。** 在仓库根运行 `cargo test --manifest-path src-tauri/Cargo.toml --locked`，再构建上述 Windows Release，运行 `npm.cmd run test:workspace`。默认使用自动生成的临时工程和源码树。[桌面测试](../tests/workspace.mjs)也可通过 `npm.cmd run test:workspace -- <本机配置文件>` 指定 JSON。字段 `ecu` 为 ECU A 应用目录，仅用于复制，`source` 为只读源码根，`tools` 为环境字段到路径的映射。测试数据和 WebView2 配置隔离，测试后清理。

| 编号 | 操作与通过条件 | 证据 |
| --- | --- | --- |
| W1 中央标签 | 通过左下角齿轮和 Ctrl+, 打开同一个设置标签。欢迎页和 Zephyr 工作台不重复放置设置。新配置默认深色，改浅色后 Ctrl+W 回到原行和滚动位置，重启保留主题。状态栏右端打开运行信息，顶栏工程名打开欢迎页 | 切换前后截图 |
| W1a 标签排序 | 拖动文件和功能页双向插入，Esc 取消，长标签栏边缘自动滚动。Ctrl+Shift+PageUp / PageDown 左右移动。保留预览位置、未保存标记、撤销栈与最近访问顺序 | [桌面回归](../tests/tabs.mjs) · `node tests/tabs.mjs` |
| W2 快捷键 | Ctrl+Shift+P 中文搜索命令，Ctrl+Shift+E 打开文件树，Ctrl+Shift+F 搜索 Heartbeat 并定位。Ctrl+PageUp / PageDown 切换标签，Ctrl+B、Ctrl+J 切换左栏、输出。依次按 Ctrl+K、Z 进入专注模式，Esc 返回。Ctrl+I、Ctrl+Shift+H、Ctrl+Shift+M 不触发旧动作 | 操作记录 |
| W1a 顶栏 | 用 `node tests/workbench.mjs` 检查板卡定位、配置切换、草稿保护和信任提示。另手测标题栏拖动、双击最大化和还原。在最小窗口检查布局 | 桌面截图 |
| W2a 右栏 | 启动右栏关闭。Ctrl+Alt+B 打开，从[五项工具](02-architecture.md#tools)中勾选两项并完成。分别折叠、移除、从命令面板再打开。切换设置不影响右栏。将输出从底部移到右侧再还原，确认终端与串口会话保留。保持右栏打开退出，重启后右栏关闭，再打开仍保留勾选。清空选择后可重新选择，只显示功能说明 | 重启前后截图 |
| W3 文档状态 | 验证[预览与保留](02-architecture.md#工作台交互与工程会话)、独立光标、滚动与撤销栈。关闭后台文件或退出整窗可取消，放弃时只关闭指定范围。20 轮关闭最后一个文件后，编辑器和模型数均归零 | [文档测试](../tests/documents.mjs)与[窗口测试](../tests/window.mjs) |
| W3a 简化模式 | 用生成的 1 MiB、2 MiB、多字节与超长单行样本检查[阈值](01-technology.md#性能优化原则)。确认简化后仍可编辑、撤销和恢复滚动，切回普通文件恢复高亮与折叠 | 开发模式自动化断言 |
| W4 工程会话 | 首次进入欢迎页。打开 A，从软件切换至 B，取消切换时保留 A。切换成功后只显示 B，直接退出再启动恢复 B 的文件、位置和配置。主动关闭工程或目录失效时回到欢迎页，恢复时不运行任务 | 两个独立工程的切换与重启记录 |
| E1 环境验证 | 从桌面打开外置应用，手选工作区、虚拟环境、SDK 和本机工具。验证路径与板卡，重启保留选择。实际 topdir 和 CMakeCache 与当前选择一致，系统环境未改 | 探测报告及缓存摘录 |
| E2 环境缺失 | 分别模拟无 west、有 west 但无 build 扩展、错误 SDK、缺烧录器。准确指出缺失项和修复入口。最后一种仍能 Build。修正后无需重启 | 四条错误与重试结果 |
| E3 工程边界 | 未信任工程不启动工具和终端。中文空格路径可打开、保存，参数不拆分。与同路径 CLI 对照，若上游不支持则记录阻塞，不标通过 | 进程调用记录与路径 |
| E4 自选路径 | 离线使用分散在不同磁盘和目录的源码、工作区、SDK、Python 和工具。先只手填 CMake，其他项保持未配置，再逐项浏览选择。覆盖安装根、bin 和 exe。重启后选择仍生效，无下载、安装、迁移或全局环境修改 | 设置页及路径记录 |
| E5 工具冲突 | 系统 PATH 有另一份 CMake，指定路径优先。核对新终端、构建日志及缓存里的 CMake、Ninja、Python、SDK 与源码，并核对模拟烧录调用中的 CLI 路径。指定另一目录中的 Ninja，确认首次构建与增量构建均使用该文件。有有效虚拟环境时故意填错 Python 或 west 仍须阻断，修复后可继续 | 实际路径与缓存摘录 |
| E6 源码检索 | 仅选外部源码目录，未配置 SDK 或 west 也能查找 `include/zephyr/kernel.h`，按内容搜索并打开到行。切换到第二棵源码树后，结果均来自新根，不能越界写入 | 两组结果的绝对路径与行号 |
| E7 环境切换 | 两套命名环境分别关联构建配置。切换后检查新终端与实际构建路径，原终端保留原标识。故意混用工作区与源码或复用冲突缓存，提示修正并阻断错误构建和烧录，原目录保持完整 | 快照、错误信息与调用次数 |
| D1 编辑 | 从文件树打开 C、头文件和 prj.conf。检查 C 高亮、查找替换、多光标、撤销重做、跳转与标签切换。中文输入法组词、取消和提交均无重复。Ctrl+S 后重开内容一致 | 操作录像或自动断言 |
| D2 保存保护 | 分别使用 UTF-8 有无 BOM、LF 和 CRLF。除编辑区域外字节保持一致。外部修改、写保护、关闭未保存标签均不能静默丢失内容 | 文件差异与提示 |
| B1 配置 | 搜索并选择 nucleo_g474re，建立两套不同构建目录的配置，复制、改名、切换、重启、删除。实际命令跟随选择，删除配置保留产物 | 配置与参数对照 |
| B2 构建 | 空目录首次构建和无修改增量构建都成功。实时可见日志，退出码为 0，板卡、应用、ELF、HEX 和 runner 一致。错误板名、错误 SoC 后缀、复制来的缓存、非空未知目录必须阻断，不清空目录。空 HEX、校验和或内容不符、runner 未知时不得显示烧录就绪 | 两份构建日志、缓存、产物摘要 |
| B3 编译失败 | 保留旧 HEX，在副本引入已知 C 语法错误后点「烧录」。能从日志跳到对应文件行，状态失败，runner 调用 0 次。修复后可重试 | 退出码、诊断位置、调用计数 |
| B4 取消与竞争 | 在环境探测期间取消，不得继续启动构建。长构建重复点击不启动第二条任务。取消后 5 秒内回收受管进程树，首次新建目录在缓存产生前取消可原路径重试。构建中再编辑或在烧录前替换 HEX，禁止继续烧录 | 进程树、状态转移和调用记录 |
| B5 日志目录 | 用 `node tests/logs.mjs` 验证中文空格路径、错误输入、重启和恢复默认。切换目录后旧任务仍可查看，新任务的编译和烧录日志使用同一新目录。日志写入不误触发工程变化检测 | 设置截图与两段日志路径 |
| T1 终端 | 在内置 PowerShell 验证工作目录、Python、west topdir。测试输入回显、窗口缩放、Ctrl+C、退出重开。关闭终端不影响正在运行的 IDE 构建 | PTY 记录 |
| S1 串口 | 枚举、连接、清屏、导出、断开再连接。模拟占用及 USB 拔插，显示明确原因，释放句柄，不跳到其他端口。复连后能收新数据 | 导出文件及端口事件 |
| F0 写入保护 | 确认前取消、改写 HEX、修改工程文件或环境后，模拟 runner 调用均为 0。成功时只调用一次，参数包含同一目录、禁止重建、指定 runner 与手选 CLI，状态为待串口验证 | 调用次数、命令和两个阶段的日志 |
| F1 烧录失败 | 模拟无探针、runner 非零退出和中途断连。界面保留错误及退出信息，不显示验证通过，不自动重试。恢复后可由用户再次发起 | 模拟记录及失败日志 |

<a id="performance"></a>

## 3. 性能目标与测量

使用同机 Windows x64 Release 构建，固定工程、字体、窗口尺寸和缩放。理想目标用于优化，可接受上限用于 MVP 验收。下列数值均为目标，缺少实测数据时标记待测。

| 指标 | 理想目标 | 可接受上限 |
| --- | ---: | ---: |
| 安装包体积，不含系统 WebView2 | 20 MB | 40 MB |
| 热启动至可编辑 P95 | 1 秒 | 2 秒 |
| 空闲私有工作集合计 | 150 MiB | 250 MiB |
| 空闲 CPU 占整机比例 | 0.5% | 1% |
| 空闲编辑响应 P95 | 16 ms | 50 ms |

- **安装与启动**　固定同一种安装包格式，记录压缩安装包的字节数，1 MB 按 1,000,000 字节计算。预热一次，每次退出应用及关联进程后重新启动，共 20 次。从进程创建到恢复工程并在 main.c 中显示首个测试字符计时。重启系统后的首次启动单独报告。
- **空闲占用**　打开 main.c 和 prj.conf，关闭终端、串口及构建任务。静置 30 秒，每秒采样一次，共 60 秒。合计 Sylph 与其 WebView2 子进程，取内存中位数和 CPU 平均值。另列 west、编译器、未来 clangd 的开销及完整会话峰值。
- **编辑响应**　在 main.c 和固定 1 MiB 的 C 文件各输入 200 次，分别测按键到字符可见帧的延迟，记录显示刷新率。仅测到 JS 回调时长时单列，不替代可见帧测量。所有 P95 用最近秩法，保留原始样本。
- **并发压力**　每秒 1,000 行带序号及时间戳的模拟构建日志，持续 60 秒，同时编辑、切标签、接收串口。编辑响应 P95 ≤ 100 ms，日志可见延迟 P95 ≤ 250 ms。核对落盘 60,000 行和每路序号，无丢行、卡死或串流混淆。
- **资源释放**　连续 20 轮开关文件、终端、串口，记录稳定后占用和模型数。应用退出后无遗留受管进程，串口可重新打开。

## 4. 实板闭环 H1

1. **编辑**　在 Sylph 中修改验收副本 `firmware/ecu_a/src/main.c` 的启动状态字符串，附上从未使用过的短标记，例如 `SYLPH-A-4821`。保存并重开核对。标记必须进入固件输出，单改注释无效。
2. **构建**　选择 ECU A 配置，点击「构建」。核对板目标、退出码、runner、HEX 路径和摘要。旧缓存和基线产物不能混入。
3. **烧录**　确认仅连接指定测试板，点击「烧录」。记录本轮增量构建、实际烧录命令和结果。确认烧录使用同一目录及核对后的镜像。
4. **串口**　打开 ST-LINK 虚拟串口，清屏、开始记录并按板上 RESET。10 秒内在这次复位后的新数据中看到 `ECU_A`、`nucleo_g474re/stm32g474xx` 和本轮标记。记录后续 10 秒输出，与命令行基线对照。ADC 精度、CAN 回环和双板通信不纳入 IDE 验收。
5. **复验**　换一个全新 B 标记并保存，直接点击「烧录」。重复第 3、4 步。本轮 HEX 摘要必须变化，新复位日志只能出现 B 标记，不能出现 A。只看到固定的 System Started 或仅有烧录退出码 0 均不足以通过。
6. **收尾**　导出两轮日志，断开串口，检查原仓库无改动。记录测试板最终留存的固件版本。若测试约定要求恢复原固件，使用此前核实的基线镜像恢复并再次确认。

## 5. 阶段验收记录

<a id="alpha"></a>

### P5.1 · Windows x64 候选包

工作台改版由用户确认，基线为 `f330b41`。[打包与复测命令](04-implementation.md#windows-x64-候选包)在仓库根目录执行。

- **本地打包通过。** `v0.2.0-alpha.1` 当前用户 NSIS 安装包 3,750,355 字节，免安装 ZIP 4,668,700 字节。两份包的 SHA-256 与 `target/releases/v0.2.0-alpha.1/SHA256SUMS.txt` 一致。安装包低于 20 MB 理想目标。
- **解包验证通过。** 分别验证 x64 主程序、Apache-2.0 文本和第三方声明。使用独立 WebView2 配置启动包内程序，核对版本、默认深色、示例编辑及撤销。截图在本机 `src-tauri/target/alpha-check-FS03Xy` 和 `alpha-check-xVybLb`。
- **软件回归通过。** Rust 18 项测试、格式检查、Clippy、Svelte 检查、生产版编辑器、工作台、窗口保护、标签拖动、临时工程、日志设置、PowerShell 和模拟串口。未连接设备。
- **空闲抽测。** `node tests/idle.mjs` 使用 `hello_sylph` 隔离副本，1240 × 800，打开 main.c 和 prj.conf。静置 30 秒，计数器预热后测 60.36 秒，共 7 个进程，私有工作集中位数 173.7 MiB，平均 CPU 0.30%。内存满足上限，尚未达到理想目标。原始数据在 `src-tauri/target/idle-LP4pio/idle.csv`。
- **待验。** 在干净 Windows x64 环境实际安装、启动和卸载，确认缺少 WebView2 时的安装体验。完整工程启动、编辑响应和并发压力仍待测。包未签名，本轮未对候选包重新实板验收，不能用 P5 记录替代。

<a id="p5-results"></a>

**P5 用户实板验收。** 用户确认 MiniECU ECU A 在 NUCLEO-G474RE 上首次编译、增量编译和其余实板流程通过。实际构建目录为 `build/sylph__ecu_a`。本机原日志位于 `%LOCALAPPDATA%\sylph-ide\logs`，首次构建 `task-1-1798539878985.log` 生成 ELF，增量 `task-2-1798540006591.log` 无需重编，`task-8-flash-1798540197625.log` 记录下载完成与复位。双标记与串口结果按用户反馈记录，未独立核对两轮串口原文及 HEX 摘要。

**P5 软件回归。** Windows x64 Release（未打包），沿用下方 P4.1 的 MiniECU 隔离副本。Rust 18 项测试、格式、Clippy、Svelte 检查及编辑器、窗口和工程回归通过。原 ECU A 四个文件 SHA-256 未变。

- **E5、B5**　实板反馈修订后，已选虚拟环境 Python 不再提示系统副本。日志目录设置、重启持久化、恢复默认和错误输入通过。真实增量编译与模拟烧录两份日志落在同一自选目录，切换后旧任务仍能查看。同目录新增源码仍会阻止模拟烧录。

- **F0–F1**　真实 west 编译，烧录阶段使用记录参数的模拟 west。取消、替换 HEX、改写 `.config`、外部工程写入及编译失败均未调用模拟 runner。无探针、断连和成功分别只调用一次，退出码为 7、8、0。已核对手选 CLI、构建目录和禁止重建参数，成功后仍提示待串口验证。
- **T1**　桌面 PowerShell 已验证信任拦截、工作目录、Python 3.12.10、west topdir、Ctrl+C、隐藏、缩放和退出重开。构建期间切到终端并结束会话，IDE 的 MiniECU 增量构建仍以 0 退出。探测页正确显示 STM32CubeProgrammer v2.23.0。
- **S1**　Rust 模拟流与 Edge 模拟端口覆盖占用、分包中文、收发、清屏、截断、导出文本、拔出及重连。自动化未操作真实设备。
- 本机证据位于 `src-tauri/target/p41-my89ep6y` 的 `confirm-p5.png`、`mocked-p5.png`、`terminal-p5.png`、`serial-p5.png` 和 `mock-p5/calls.log`。

<a id="p41-results"></a>

**P4.1 构建回归。** Windows x64 Release，MiniECU `d419d33` 工作树 `firmware/ecu_a` 隔离副本，Zephyr 4.5.99，SDK 1.0.1。手选无效 Python 和 west 时阻断，独立指定的 Ninja 与实际缓存一致。最终版探测取消 162 ms、构建取消 189 ms（从点击到界面结束），保留未完成目录后原路径重试成功。目标 `nucleo_g474re/stm32g474xx`。首次、增量、诊断跳转、修复重试、Clean 和 Pristine 通过。错误 SoC 后缀和复制来的缓存均被阻断。空 HEX、runner 缺失、校验和正确但数据与 ELF 不符分别阻断烧录资格，恢复后核验通过。本机证据在 `src-tauri/target/p41-my89ep6y` 的 `ready.png` 和 `empty-final.png`。Rust 12 项测试、格式检查、Clippy 和编辑器、窗口、工程回归通过。未操作实板。

<a id="p3-results"></a>

**P3 自动化验证。** Windows x64 Release 构建成功，Rust 7 项测试、开发版和生产版编辑器回归、原生窗口关闭保护均通过。[桌面测试](../tests/workspace.mjs)使用 MiniECU `d419d33` 工作树的 ECU A 隔离副本（含本地 `main.c` 和 `prj.conf` 修改），验证文件操作、保存冲突、工程切换、进程重启恢复及路径失效回退。手填本机路径，验证 Zephyr 4.5.99 与 SDK 1.0.1 的目录和版本文件、源码检索与只读跳转。原应用 4 个文件哈希未变。截图位于本机 `src-tauri/target/p3-workspace.png`。未覆盖系统文件选择对话框、工具进程和实板操作。

**P2b 同机对照。** Windows x64 Release，独立 WebView2 测试配置，打开示例 main.c、prj.conf，静置 30 秒后采样 60 秒，合计 7 个进程。P2a 为最接近的只读基线。该结果只反映内置示例，不能替代完整工程验收。

| 阶段 | 可执行文件字节数 | 空闲私有工作集中位数 | 平均 CPU |
| --- | ---: | ---: | ---: |
| P2a | 8,923,648 | 135.7 MiB | 0.42% |
| P2b | 9,797,632 | 168.2 MiB | 0.33% |

本机样本位于 `src-tauri/target/sylph-p2a-idle.csv` 和 `src-tauri/target/sylph-ide-idle.csv`。可执行文件体积不计作安装包指标。

| 字段 | 填写内容 |
| --- | --- |
| 测试版本 | Sylph 版本、MiniECU 提交和差异、Windows 与工具版本 |
| 功能结果 | 每个用例的实际结果、证据路径、失败原因和复测结论 |
| 性能结果 | 构建版本、原始样本、统计值、是否达标及超标项 |
| 实板证据 | 探针和串口、A/B 标记、构建和烧录日志、HEX 摘要、复位后串口记录 |
| 人工验收 | 审核人、日期、决定、尚未解决的问题 |

AI 按授权执行构建与测试、修复问题，用户确认验收结果。硬件操作需单独授权。任一必测项缺证据、阻塞或失败，均不宣布 MVP 验收通过。
