<div align="center">
  <img src="assets/sylph.png" alt="Sylph Logo" width="120" />

  # Sylph IDE

  **Light as air. Close to the metal.**

  **让 Zephyr 开发，轻得像一阵风。**

  一款为 Zephyr RTOS 而生的独立轻量级 IDE，写代码、编译、烧录、看串口、打断点，都在同一个窗口里自然发生。

  [![Release](https://img.shields.io/github/v/release/kyrtari/Sylph-IDE?label=release&color=14b8a6&style=flat-square)](https://github.com/kyrtari/Sylph-IDE/releases/latest)
  [![Platform](https://img.shields.io/badge/platform-Windows%20x64-2563eb?style=flat-square)](https://github.com/kyrtari/Sylph-IDE/releases/latest)
  [![License](https://img.shields.io/github/license/kyrtari/Sylph-IDE?color=0f766e&style=flat-square)](LICENSE)
  [![Built with](https://img.shields.io/badge/built%20with-Tauri%202%20%2B%20Rust%20%2B%20Svelte%205-1e293b?style=flat-square)](docs/01-technology.md)

  [⬇️ 下载 Windows 版](https://github.com/kyrtari/Sylph-IDE/releases/latest) · [🚀 三分钟上手](#quick-start) · [✨ 为什么选 Sylph](#why-sylph) · [🛠️ 文档与源码](#docs) · [💬 反馈问题](https://github.com/kyrtari/Sylph-IDE/issues)
</div>

---

<p align="center">
  <img src="assets/workbench.png" alt="Sylph 深色工作台：左侧工程树，中间 main.c，右侧串口监视器" width="100%" />
</p>

## 🌬️ 为什么做 Sylph？

做 Zephyr 开发，你大概熟悉这样的节奏：在编辑器里改两行代码，切到终端敲 `west build`，再切到串口工具按一下复位——窗口开了一排，注意力却被切得粉碎。更别提多个项目各用一套 SDK 或工具链时，改 `PATH`、激活虚拟环境、担心构建缓存串味。

**Sylph 想把这段流程收拢回一个干净、轻快的工作台。**

- **不绑架你的工程**：平时怎么用 `west build`，现在还怎么用。源码、SDK、构建目录留在原来的地方，Sylph 不强行迁移，也不改写系统全局环境变量。
- **不需要先装一个「大平台」**：独立安装、独立运行，无需 VS Code，也不用到处找兼容的插件组合。打开就是一个为 Zephyr 布置好的桌面。
- **改动有没有上板，一眼就知道**：刚写的字符串，编译进固件，烧进板子，下一秒从串口里冒出来。没有「我真的刷进去了吗？」的灵魂拷问。

---

<a id="why-sylph"></a>

## ✨ 为什么选 Sylph？

### 🪶 轻，是刻在骨子里的

Sylph 的名字意为「风之精灵」，呼应 Zephyr 的西风。轻盈不是口号，而是每一处具体的取舍：

- **小体积，解压就能跑。** 复用系统 WebView2，不打包整个 Chromium。首个正式版 `v0.3.0` 的安装包约 **3.85 MiB**，免安装 ZIP 约 **4.81 MiB**。
- **用到哪儿，加载到哪儿。** Monaco 编辑器、终端视图和 PTY 都按需加载。配好 `clangd` 并构建一次，打开工程里的 C/C++ 文件时，Sylph Sense 就会在后台为当前构建配置建索引，连这块板子用到的 Zephyr 驱动也算上。
- **大文件也有分寸**：遇到 2 MiB 以上或超长单行的文件，会提示进入简化模式——保留编辑和撤销，暂时收起高亮与折叠，让界面保持响应。

> 想翻翻驱动实现，但不想配环境？「Zephyr 源码浏览与检索」只需要你指定一个源码目录，**不需要 SDK、west 或有效构建**。源码全程只读打开，尽管放心大胆地翻。

### 🎛️ 工具链你做主，PATH 不打架

每个项目都有自己的脾气，Sylph 选择尊重它。

- **命名环境，随工程切换**：west 工作区、Zephyr 源码、SDK、Python 虚拟环境、CMake、Ninja、STM32CubeProgrammer 都可以分别指定。它们可以散在不同磁盘、不同目录，甚至路径里带中文和空格。
- **多套环境并存**：项目 A 用旧 SDK，项目 B 用新源码？建两套命名环境，各自绑定「构建配置」。切换工程时自动切换环境快照，不碰系统 PATH，也不靠修改缓存碰运气。
- **工具用的是哪一份？** 界面上能看到实际用到的路径和版本。构建前还会核对 `CMakeCache.txt`，发现板卡、源码或工具链与当前配置冲突时会明确拦下。Sylph 不会擅自联网下载工具链。
- **环境隔离的内置终端**：习惯敲命令？内置 PowerShell 终端直接带着当前构建环境启动。`Ctrl+J` 收起面板，终端和串口连接照样保留。

### ⚡ 从一行代码，到串口里的回应

Sylph 把「改代码 → 看报错 → 烧录 → 验输出」串成了一条顺手的闭环：

1. **写代码顺手。** 多光标、查找替换、标签页拖动排序和独立撤销栈一应俱全。接上 `clangd`，写 C/C++ 时就有了代码补全和实时诊断。想知道一个函数在哪儿实现、又被谁调用？右键就能「转到定义」和「查找引用」，键盘党直接按 `F12` 和 `Shift+F12`。
2. **报错一键跳回现场**：按 `Ctrl+Shift+B` 构建，日志实时滚动。GCC 报错带了文件和行号？点一下，直接跳回出错的那一行。构建目录支持 Build、Clean、Pristine 与 Stop。
3. **烧录前，先替你多想一步**：点击「烧录」，Sylph 先跑一次增量构建，再核对板目标、`zephyr.elf` 与实际烧录的 `zephyr.hex` 是否一致、校验和与内容摘要是否对得上。确认无误后，由你点头确认，才调用烧录器写入。
4. **串口就在代码旁边**：打开串口面板，选好 COM 口和波特率，连接、复位开发板。支持 UTF-8 流式解码、文本发送（可选行尾）、跟随滚动、清屏与日志导出。面板拖到右边当副屏，也不中断连接。

### 🔎 明明在 `prj.conf` 里写了，怎么没生效？

做 Zephyr 开发，最让人挠头的，往往是「我写了什么」和「最后编进去了什么」对不上。

写 `CMakeLists.txt` 时，敲到 `target_sour` 就能补出 `target_sources`。写 `Kconfig` 和 `prj.conf` 时，Sylph 也分得清哪里该写 `GPIO`，哪里该写 `CONFIG_GPIO`。改已有的配置名，等号和后面的值还给你留着。**这些高亮和补全不用装 clangd。**

编译完，按 `Ctrl+Alt+B` 拉开右栏，挑几样顺手的工具放在代码旁边。

- **这个选项到底开没开？** 在「Kconfig 快速查询」里搜 `CONFIG_GPIO`，看这次构建生成的 `.config`。想知道 `led0` 最后指向哪个节点？去「Devicetree 查看器」里搜一搜生成的 `zephyr.dts`。
- **多开一个功能，固件胖了多少？** 打开「构建资源分析」，先看一眼从 ELF 估算出的 Flash 和 RAM 占用。保持窗口开着，改一行 `prj.conf`，用同一套构建配置再编译一次，前后差了多少就能看到了。
- **这个函数的参数又记混了？** 接上 `clangd`，把光标停在函数名上，「Zephyr API 参考」就会显示可用的声明和说明。文件翻不到头时，点「代码大纲」里的函数名就能跳过去。

### 🛡️ 把「误刷」挡在发生之前

固件烧录最怕的不是慢，而是把不对的镜像刷进不对的板子，或者清掉不该清的目录。Sylph 在任务链上设了几道硬闸：

- **编译失败，绝不碰旧固件**：烧录按钮触发的构建只要失败，流程立即终止，板子里原来的程序安然无恙。
- **代码变了，凭据作废**：增量构建完成后如果你又改了代码、换了配置、动了工程源码，或者替换了 HEX 文件，先前的「烧录资格」自动失效，必须重新构建核对。
- **不悄悄清空目录**：默认不启用自动 `--pristine`，不复用来源不明的非空目录；发现 CMake 缓存与当前环境冲突时提示换新目录。首次构建失败或取消留下的不完整新目录，也会被妥善改名保留，方便原路径重试。
- **陌生工程，先读读再说。** 确认信任前，你照样能读写代码。构建、终端、`clangd` 和 GDB 都会等你点头。
- **写入期间不添乱**：烧录器开始写入后禁用普通取消，关闭窗口也会提示等待；任务日志和串口数据只当文本展示，绝不会被当成命令执行。

### 🏠 一个懂你的桌面工作台

- **回到上次离开的地方**：下次启动自动恢复上次的工程、打开的文件标签顺序、光标位置、滚动位置和布局——但不会擅自运行任何构建或烧录任务。
- **用惯了 VS Code？** `Ctrl+P` 找文件、`Ctrl+Shift+P` 打开命令面板、`Ctrl+Shift+F` 全局搜索、`Ctrl+B` 收放侧栏。想安静写会儿代码，按 `Ctrl+K` 再按 `Z` 进入专注模式，`Esc` 随时回来。中文输入法组词时也不抢键。
- **深浅双色，各取所需**：默认深色主题，按 `Ctrl+,` 打开设置即可切换浅色，调整字号、行号与自动换行，即时预览。
- **装在 D 盘，日志和缓存也跟着走。** 程序目录下，`log` 放日志，`roming` 放缓存，`.sylph` 放设置。想给日志和缓存分别换个地方，或者看看缓存占了多少空间、顺手清一清，都在「工作台设置」里。

---

<a id="quick-start"></a>

## 🚀 三分钟上手

Sylph 首个正式版 [`v0.3.0`](https://github.com/kyrtari/Sylph-IDE/releases/tag/v0.3.0) 已经可以下载了。准备一台装有 WebView2 的 **Windows x64** 电脑，挑个当前用户能写入的目录，就可以开始了。

| 版本 | 下载 | 适合谁 |
| --- | --- | --- |
| **安装包** | [`Sylph-IDE_0.3.0_x64-setup.exe`](https://github.com/kyrtari/Sylph-IDE/releases/download/v0.3.0/Sylph-IDE_0.3.0_x64-setup.exe) | 日常使用推荐。为当前用户安装，安装向导可选简体中文或英文 |
| **免安装包** | [`Sylph-IDE_0.3.0_x64.zip`](https://github.com/kyrtari/Sylph-IDE/releases/download/v0.3.0/Sylph-IDE_0.3.0_x64.zip) | 想先试试手感？完整解压后，双击 `sylph-ide.exe` 即可 |

> 这个版本还没做 Windows 代码签名。下载后建议对照 [`SHA256SUMS.txt`](https://github.com/kyrtari/Sylph-IDE/releases/download/v0.3.0/SHA256SUMS.txt) 核对文件完整性。从 Alpha 版升级的朋友，首次打开工程时可能需要重新确认信任。

### 手边没开发板？先玩玩内置示例

不需要安装 Zephyr，也不用连任何硬件。打开 Sylph，在欢迎页点开内置示例 [`hello_sylph`](samples/hello_sylph)，按 `Ctrl+Shift+F` 搜索 `Heartbeat`，就能看到每秒打印一次计数的代码。

再打开 `prj.conf`，另起一行敲下 `CONFIG_`，按 `Ctrl+Space` 看看有哪些补全提示。示例里的改动只存在内存中，随便折腾，不会弄乱仓库文件。

### 打开你自己的工程

真正编译和烧录时，请确保本机已备好 Zephyr 源码、SDK、Python 虚拟环境和构建工具（烧录还需要 STM32CubeProgrammer 与对应探针驱动）。

1. **打开文件夹，确认信任**：在欢迎页选择工程目录。确认来源可信后，允许 Sylph 运行本地工具。
2. **配好「Zephyr 环境」**：在左侧「Zephyr 工作台」进入「Zephyr 环境」，填好 West 工作区、Zephyr 源码、SDK 和 Python 虚拟环境（west、CMake、Ninja 等可按需单独指定），点击「保存并应用」。
3. **新建「构建配置」并编译**：选择刚建好的环境和目标板（如 `nucleo_g474re`），填好应用目录（应用在工程根目录就填 `.`）和一个独立的构建目录，保存后按 `Ctrl+Shift+B`。

想试试跨文件跳转？在「Zephyr 环境」里选好 `clangd.exe` 并保存。构建生成 `compile_commands.json` 后，打开 `main.c`，把光标放在 `k_msleep` 这样的函数名上，按一下 `F12`。

> 底栏还显示「Sylph Sense · 正在索引」？不用等，照常写代码就好。全量后台索引默认开启，在「工作台设置」里关掉它，已打开文件的补全依然可用。

### 来个 1 分钟实板闭环

1. 在启动 `printk` 里加一句标记，比如 `"boot-42\n"`，保存。
2. 只连接目标开发板，确认「Zephyr 环境」里已指定 STM32CubeProgrammer 路径，点击顶部 **「烧录」**。
3. 增量构建通过后，核对目标板、固件与烧录器信息，点击 **「确认烧录」**。
4. 打开 **「串口」** 标签，选择端口号和固件对应的波特率（例如 `115200`，8N1、无流控），连接并复位开发板——看到 `boot-42` 出现在屏幕上，刚才的改动就真的在板子上跑起来了。

### 串口只打了一行，程序跑哪儿去了？

这时候，打个断点往往比再加十行 `printk` 管用。

1. 在「Zephyr 环境」里选好交叉 GDB（例如 `arm-zephyr-eabi-gdb.exe`）。确认板上固件和当前构建的 `zephyr.elf` 对得上，再自行启动本机 GDB Server（例如 OpenOCD）。
2. 在想停下来的那一行按 `F9`，用 `Ctrl+Shift+D` 打开调试面板，核对端口（默认 `3333`）。按 `F5` 连接，暂停后再按 `F5` 继续。
3. 命中断点后，看看调用栈和寄存器。`F10` 单步跳过，`F11` 进入函数，`Shift+F11` 跳出来。看完按 `Shift+F5` 断开。

> 连接调试可能让固件暂停。板子上接着电机之类的执行器时，先把它们隔离好。Sylph 不会在连接时自动烧录或复位。

---

## 🧭 当前边界与路线图

如果你正打算用 Sylph 打开手头的工程，可能还关心这几件事。

| 你可能想问 | `v0.3.0` 现在能做到哪一步 |
| --- | --- |
| **能同时开两个工程吗？** | 一个窗口一次打开一个工程。按 `Ctrl+R` 从最近工程里切换，每个工程都能保存多套构建配置。 |
| **补全里有这个选项，就一定能用吗？** | Kconfig 补全帮你找名字。依赖是否满足、选项最终有没有启用，要看这次构建的结果。 |
| **我的板子能一键烧录吗？** | 目前仅支持 **STM32CubeProgrammer 的标准 SWD 配置**。MiniECU 已在 **NUCLEO-G474RE** 上走通[编译、烧录和串口验证](docs/03-acceptance.md#p5-results)。 |
| **调试在实板上试过了吗？** | 目前只连接本机 GDB Server。断点、单步、调用栈和寄存器已在候选版通过 [QEMU 调试回归](docs/03-acceptance.md#p7)，MiniECU 实板调试还待验证。 |

<details>
<summary><b>🗺️ 接下来会发生什么？（点击展开路线图）</b></summary>

首个正式版发布后，Sylph 进入了维护和优化阶段。接下来，我们会在更大的工程上测一测建索引时的内存占用和编辑手感，也会继续验证 MiniECU 实板调试和 Windows 下的安装、升级与卸载。

如果你手头正好有个让 Sylph 跑起来有点吃力的工程，欢迎告诉我们工程有多大、用了哪块板子，以及从哪一步开始感觉慢了。

</details>

---

<a id="docs"></a>

## 🛠️ 深入了解与技术栈

Sylph 的前端只负责「好看、好点、响应快」，脏活累活交给 Rust：文件读写、环境探测、任务调度、PTY 和串口都在后端独立处理，阻塞 I/O 不卡界面。

| 层级 | 技术 | 在 Sylph 里负责什么 |
| --- | --- | --- |
| **桌面壳与通信** | Tauri 2 + WebView2 | 原生窗口、权限边界、前后端有序 Channel 通信 |
| **工作台界面** | Svelte 5 + TypeScript + Vite | 工程树、构建配置、面板布局与状态栏（Node.js 仅开发打包时需要） |
| **代码编辑器** | Monaco Editor | 文档模型、撤销栈、多光标、查找替换，以及 CMake 与 Kconfig 的高亮和补全 |
| **C/C++ 语言服务** | clangd + LSP | 结合当前构建的 `compile_commands.json`，提供补全、诊断、定义跳转和引用查找 |
| **固件调试** | GDB/MI | 连接本机 GDB Server，设置断点、单步执行、查看调用栈和寄存器 |
| **核心大脑** | Rust | 工程会话、不可变环境快照、进程树管理、目录与镜像一致性校验 |
| **终端与串口** | xterm.js + portable-pty + serialport | 真 PTY PowerShell 终端，独立串口线程收发，日志分批刷新与虚拟滚动 |

想读更细的设计取舍和验收记录？

- [技术选型与性能原则](docs/01-technology.md) · [系统架构与数据流](docs/02-architecture.md)
- [测试与验收计划](docs/03-acceptance.md) · [开发准备与实施计划](docs/04-implementation.md)

<details>
<summary><b>💻 从源码运行 Sylph（点击展开）</b></summary>

先在 Windows x64 上准备好以下开发工具：

1. **Build Tools for Visual Studio**：勾选「使用 C++ 的桌面开发」，包含 MSVC x64/x86 构建工具和 Windows 10/11 SDK。
2. **Rustup（MSVC 工具链）**：`stable` + `x86_64-pc-windows-msvc`。
3. **Node.js 24 与随附 npm**。
4. **WebView2 Runtime**（系统一般已自带）。
5. **Git**。

无需全局安装 Tauri CLI、Svelte、Vite 或 Monaco，依赖都在项目内锁定。在仓库根目录打开 PowerShell：

```powershell
npm.cmd ci
npm.cmd run tauri -- dev
```

想打出完整的 Windows 发行包（免安装 ZIP + NSIS 安装包 + `SHA256SUMS.txt` + 第三方声明），运行：

```powershell
npm.cmd run release:windows
```

</details>

---

## 💬 一起让它变得更好

Sylph 诞生于真实的 Zephyr 开发需求，也在真实板卡上一步步打磨。无论你是想在日常项目里试试它，还是愿意帮我们踩一踩不同板卡的坑，都非常欢迎：

- **遇到问题 / 想支持的板卡**：去 [Issues](https://github.com/kyrtari/Sylph-IDE/issues) 提一条反馈。附上你的**开发板型号、Zephyr 版本、卡在哪一步**；如果贴日志，记得隐去私人路径和项目名。
- **觉得好用**：点一颗 ⭐ Star，让更多人看到这款为 Zephyr 吹来的「轻风」。
- **想参与共建**：开发约定见 [AGENTS.md](AGENTS.md)。

---

<div align="center">
  <sub><b>Sylph</b> 意为风之精灵，呼应 Zephyr 的西风。<br />基于 <a href="LICENSE">Apache License 2.0</a> 开源发布。</sub>
</div>
