<p align="center">
  <img src="./assets/sylph.png" width="144" height="144" alt="Sylph IDE">
</p>

<h1 align="center">Sylph IDE</h1>

<p align="center">
  <strong>Light as air. Close to the metal.</strong>
</p>

<p align="center">
  面向 Zephyr RTOS 的轻量级独立开发环境
</p>

<p align="center">
  <a href="docs/04-implementation.md">开发路线</a> ·
  <a href="docs/02-architecture.md">系统架构</a> ·
  <a href="docs/01-technology.md">技术选型</a> ·
  <a href="docs/03-acceptance.md">验收标准</a> ·
  <a href="LICENSE">Apache-2.0</a>
</p>

> **P5 · 设备联调。** 已在 Windows 上使用 MiniECU 和 NUCLEO-G474RE 完成编辑、编译、烧录与串口验证。详见[实板验收记录](docs/03-acceptance.md#p5-results)。

## 从源码启动

在 Windows x64 上准备好[开发工具链](docs/04-implementation.md)，从仓库根目录运行以下 PowerShell 命令。首次运行需要联网获取依赖，无需配置 Zephyr 或连接开发板。

```powershell
npm.cmd ci
npm.cmd run tauri -- dev
```

左下角齿轮或 `Ctrl+,` 打开工作台设置。Zephyr 工作台集中配置环境和构建，状态栏左端打开命令面板，右端显示运行信息。按 `Ctrl+Shift+P` 搜索命令，`Ctrl+B` 和 `Ctrl+J` 分别切换左栏和输出。

拖动标签名调整顺序，靠近标签栏边缘会自动滚动，按 `Esc` 取消。用 `Ctrl+Shift+PageUp / PageDown` 左右移动当前标签，`Ctrl+W` 关闭当前标签。

右栏默认关闭。按 `Ctrl+Alt+B` 选择[开发辅助工具](docs/02-architecture.md#tools)，目前可管理和折叠面板。详见[编辑器与文档验收](docs/03-acceptance.md#p2b)。

## 为什么做 Sylph

如果你的工程已经能用 `west build` 构建，打开 IDE 后也应该能沿用原来的目录、工具和命令。

应用工程和 Zephyr 源码可以放在不同的盘里，电脑上也可能同时装着两版 CMake。Sylph 的设计从三个问题出发。

- 我正在读的驱动源码，和编译器用的是同一份吗？
- 点击 Build 时，实际调用了哪个 Python、CMake 和 SDK？
- 板子上运行的，确实是我刚改过的固件吗？

Sylph 意为风之精灵，呼应 Zephyr 的西风。

## 从源码到开发板

### 沿用你自己的开发环境

从欢迎页选择「打开工程」，可直接粘贴绝对路径或浏览目录。一次打开一个工程，选择最近工程即可切换。退出时仍有工程打开，下次会恢复文件标签和编辑位置。主动关闭工程后，下次显示欢迎页。

在左侧「Zephyr 环境」手选[源码、工作区和工具路径](docs/02-architecture.md#environment)，点击「保存并应用」。可以只设置源码目录。未信任工程只校验目录和文件。信任后可探测工具、扩展和板卡。填写的无效路径会报错，只有留空的 Python、west 才会从所选虚拟环境补全。

单击预览，双击保留标签，`Ctrl+S` 保存当前工程文件。用 `Ctrl+P` 查文件名，`Ctrl+Shift+F` 搜索内容，范围可切换为只读的 Zephyr 源码。文件树悬停显示管理按钮，删除仅支持文件与空目录，确认后不可撤销。

| 想做的事 | Sylph 的设计 |
| --- | --- |
| 翻看 Zephyr 驱动实现 | 只选源码目录就能浏览、搜索和定位到行，无需先配置编译器 |
| 用指定版本的 CMake | 手动选择优先。路径失效时指出问题，避免悄悄换成 PATH 中的另一版 |
| 在两个工程间切换 SDK | 保存多套命名环境，让构建配置引用各自的环境。无需搬动文件或修改系统 PATH |
| 从终端复现一次构建 | 查看本轮工作目录、实际工具路径和命令，用相同环境打开 PowerShell |

### 编译本地应用

在「构建配置」中选择环境，指定应用目录、板目标和独立的构建目录。应用位于工程根时填写 `.`。点击「保存配置」后按 `Ctrl+Shift+B` 构建。可以从底部日志跳转到报错行，使用 Stop 取消探测或编译。Clean 和 Pristine 仅复用已核验的构建目录。

构建成功后查看实际 runner、ELF 和 HEX 摘要以及 Flash/RAM 估算。镜像核验当前面向 NUCLEO-G474RE 的 ARM ELF32 与 Intel HEX。详情见[构建和目录保护](docs/02-architecture.md#3-从编辑到烧录)。

按 `Ctrl+,` 打开「工作台设置」，在「构建与烧录日志」中填写绝对路径或浏览文件夹，点击「保存目录」。所有工程的后续任务使用新目录。历史日志留在原处，串口导出仍单独选择位置。

### 终端、烧录与串口

- **终端**　按 <kbd>Ctrl</kbd> + <kbd>`</kbd> 或点击底部「终端」，在受信任工程中启动 PowerShell。默认使用构建配置的环境，也可以明确选择系统环境。切换环境后，已有终端保持原环境，结束并重开后生效。
- **烧录**　状态栏 Flash 和构建配置页 Build & Flash 都会先增量构建。核对弹窗中的工程、板目标、镜像摘要与烧录器，确认只连接了目标板后才点击「确认烧录」。开始写入后请勿断电或拔线。当前只支持标准 STM32CubeProgrammer SWD 配置。
- **串口**　点击底部「串口」并刷新，选定端口和波特率后连接。默认 115200、8N1、无流控。可发送 UTF-8 文本，选择行尾，清屏或导出接收日志。断开后由用户手动重连。

隐藏底部面板不会结束会话。切换或关闭工程会释放终端和串口，请先导出需要保留的串口记录。

### 用一次真实的固件改动验收

首个测试对象是运行在 **NUCLEO-G474RE** 上的 **MiniECU ECU A**。我们会用一条启动消息，验证从编辑器到开发板的整条路径。

1. **编辑**　打开 `firmware/ecu_a/src/main.c`，给启动消息加上本次独有的标记。
2. **构建**　选择 `nucleo_g474re`，运行 `west build`。在实时日志里点击编译错误，回到对应的源文件和行。
3. **烧录**　点击 Flash，核对本轮构建的板卡和镜像。即使磁盘上还留着上次的 HEX，编译失败也必须阻止烧录。
4. **验证**　打开 ST-LINK 虚拟串口并复位开发板，在新输出中找到刚写的标记。换一个标记再做一次，确认板上程序确实更新了。

## 怎样衡量轻量

首版在 Windows x64 上使用 Tauri 2 和系统 WebView2。Svelte 5 与 TypeScript 负责工作台，Monaco Editor 负责代码编辑，Rust 管理文件、进程和设备。构建与烧录复用 west、CMake、Ninja 和现有工具链。

我们会从打开内置示例的工作台开始，逐步测量接入各模块后的开销。接入编辑器后，启动计时一直持续到显示第一个输入字符。统计内存时会计入 WebView2 子进程，测量编辑延迟时还会模拟编译日志持续刷屏的场景。

详见[性能预算与测量方法](docs/03-acceptance.md#performance)。当前示例数据仅供阶段比较，完整工程性能待测。

## 开发路线

| 阶段 | 交付目标 |
| --- | --- |
| P1–P2 · 工作台 | 桌面布局、Monaco 编辑器与文档管理 |
| P3 · 真实工程 | 文件与会话、手动配置工具链、Zephyr 源码检索 |
| P4 · 编译构建 | 板卡选择、构建配置、日志诊断与产物核对 |
| P5 · 设备联调 | 烧录、终端、串口，完成 MiniECU 双标记实板闭环 |
| P6–P7 · 正式版 | clangd、开发辅助工具、GDB、稳定性和安装包 |

首个可用原型目标为 **v0.2.0 Alpha**，发布进度见[实施计划](docs/04-implementation.md)。

## 参与设计

如果你也在用 Zephyr，欢迎通过 Issues 分享一个具体的开发场景。写明你的系统、开发板、工程与工具链如何分布，以及哪一步最费时间。路径中的用户名和私有项目名可以替换成示例值。

开发前请阅读[实施计划](docs/04-implementation.md)和[协作约定](AGENTS.md)。

## 许可证

Sylph IDE 采用 [Apache License 2.0](LICENSE)。第三方组件保留各自的许可证。
