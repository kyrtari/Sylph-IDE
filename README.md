<div align="center">
  <img src="assets/sylph.png" alt="Sylph" width="96" />

  # Sylph IDE

  **Light as air. Close to the metal.**

  为 Zephyr RTOS 而生的轻量桌面 IDE。<br />
  写代码、构建、烧录、串口与调试，都在同一个窗口里。

  [![Release](https://img.shields.io/github/v/release/kyrtari/Sylph-IDE?label=release&color=14b8a6&style=flat-square)](https://github.com/kyrtari/Sylph-IDE/releases/latest)
  [![Platform](https://img.shields.io/badge/platform-Windows%20x64-2563eb?style=flat-square)](https://github.com/kyrtari/Sylph-IDE/releases/latest)
  [![License](https://img.shields.io/github/license/kyrtari/Sylph-IDE?color=0f766e&style=flat-square)](LICENSE)
  [![Built with](https://img.shields.io/badge/built%20with-Tauri%202%20%2B%20Rust%20%2B%20Svelte%205-1e293b?style=flat-square)](docs/01-technology.md)

  [下载](https://github.com/kyrtari/Sylph-IDE/releases/latest) · [特性](#features) · [快速开始](#quick-start) · [技术栈](#stack) · [文档](#docs)
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/workbench-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="assets/workbench-light.png" />
    <img src="assets/workbench-dark.png" alt="Sylph 工作台：工程树、代码编辑器与串口监视器" width="100%" />
  </picture>
</p>

<a id="why"></a>

## 为什么是 Sylph

做 Zephyr 开发，不必在编辑器、终端、串口工具和环境脚本之间来回切换。Sylph 把它们收进同一个窗口：独立运行，不依赖 VS Code 或插件生态，也尊重你已有的工程与工具链。

- **轻** — 复用系统 WebView2，安装包约 4 MiB，解压即用；Monaco、终端与 PTY 按需加载。
- **不接管** — 不迁移源码或构建目录，不改系统 `PATH`，不擅自联网下载工具链。
- **懂 Zephyr** — CMake、Kconfig、`prj.conf`、Devicetree 与构建产物，都有原生的补全、视图与查询工具。
- **有分寸** — 陌生工程先确认信任；编译失败不碰旧固件；代码或配置变动后烧录凭据自动失效；实际使用的工具、配置与镜像摘要始终可见。

<a id="features"></a>

## 特性

### 环境与工具链

- **命名环境** — west 工作区、Zephyr 源码、SDK、Python 虚拟环境、CMake、Ninja、STM32CubeProgrammer、clangd 与 GDB 均可单独指定，支持跨盘、空格与中文路径。
- **自动探测** — 只读扫描环境变量（Windows 下补读注册表）、工程 `.west/config` 与常见安装位置，填入空白字段并标注来源，其它候选可直接换选；Python 与 west 只从虚拟环境推导，找不到就留空。
- **快照隔离** — 每套环境是一份不可变快照，随工程切换，互不干扰；构建前核对 `CMakeCache.txt`，环境与缓存不符时直接拦下。
- **内置终端** — PowerShell 带着当前环境启动，`Ctrl+J` 收起面板，会话照常保留。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/environment-dark.png" />
    <source media="(prefers-color-scheme: light)" srcset="assets/environment-light.png" />
    <img src="assets/environment-dark.png" alt="Zephyr 环境：自动探测填入路径并标注来源" width="100%" />
  </picture>
</p>

### 编辑与代码理解

- **Monaco 编辑器** — 多光标、查找替换、标签拖动排序、独立撤销栈；大文件自动进入简化模式，保持界面响应。
- **clangd 语言服务** — 基于当前构建的 `compile_commands.json` 提供补全、诊断、转到定义与查找引用；Sylph Sense 在后台为当前构建配置建立完整索引，包括参与构建的 Zephyr 驱动。
- **原生 Zephyr 补全** — CMake、Kconfig 与 `prj.conf` 的高亮和补全不依赖 clangd，修改已有配置项时保留等号与值。
- **源码只读浏览** — 指定一个 Zephyr 源码目录即可搜索与跳转，不需要 SDK、west 或有效构建。

### 构建与烧录

- **构建任务** — Build / Clean / Pristine / Stop，日志实时滚动，GCC 诊断点击即跳回对应行。
- **构建参数** — 额外 `.conf` / `.overlay` 文件与 `-DCONFIG_*` 参数经过白名单校验，写入构建命令，并纳入缓存核对与烧录凭据。
- **烧录核对** — 先做增量构建，再核对板目标、`zephyr.elf` 与实际写入的 `zephyr.hex`、校验和与内容摘要，确认后才交给 STM32CubeProgrammer 写入；编译失败绝不触碰旧固件。

### 观察与调试

- **串口监视器** — UTF-8 流式解码、文本发送、跟随滚动、清屏与日志导出，可停靠到右侧与代码并排。
- **GDB 调试** — 连接本机 GDB Server，断点、单步、调用栈与寄存器都在同一个面板里。
- **开发辅助工具** — Kconfig 快速查询、Devicetree 查看器、构建资源分析、Zephyr API 参考与代码大纲：配置有没有生效、固件大了多少，都可以直接查。

### 工作台

- **会话恢复** — 下次启动回到上次的工程、标签顺序、光标与布局，但不会自动运行任何任务。
- **VS Code 键位** — `Ctrl+P` 查找文件、`Ctrl+Shift+P` 命令面板、`Ctrl+Shift+F` 全局搜索、`Ctrl+B` 收放侧栏、`Ctrl+K Z` 专注模式；中文输入法组词时不抢键。
- **双主题** — 深色与浅色即时切换，字号、行号与自动换行可调。
- **数据随身** — 设置、日志与缓存跟随程序目录，可分别指定位置。

<a id="quick-start"></a>

## 快速开始

Windows x64 · 需要 WebView2 Runtime（Windows 11 已内置）。从 [Releases](https://github.com/kyrtari/Sylph-IDE/releases/latest) 下载安装包，或选择解压即用的免安装 ZIP。

1. **打开工程** — 选择工程文件夹并确认信任。
2. **配置环境** — 进入「Zephyr 环境」，点击「自动探测」填入空白项，核对后保存；也可以逐项手选。
3. **构建与烧录** — 在「构建配置」选择环境、板卡、应用目录与构建目录，按 `Ctrl+Shift+B` 构建；点击「烧录」，核对后确认写入。

欢迎页提供内置示例 `hello_sylph`，无需安装 Zephyr 或连接开发板，编辑内容只保存在内存中。

<a id="stack"></a>

## 技术栈

| 层 | 技术 |
| --- | --- |
| 桌面壳 | Tauri 2 · WebView2 |
| 界面 | Svelte 5 · TypeScript · Vite |
| 编辑器 | Monaco Editor |
| 语言服务 | clangd · LSP |
| 核心 | Rust |
| 终端与串口 | xterm.js · portable-pty · serialport |
| 调试 | GDB/MI |

界面只负责交互；文件、环境探测、任务调度、PTY 与串口由 Rust 后端处理，阻塞 I/O 不占用 UI 线程。

<a id="docs"></a>

## 文档

- [技术选型与性能原则](docs/01-technology.md)
- [系统架构与数据流](docs/02-architecture.md)
- [开发准备与实施计划](docs/04-implementation.md)
- [界面设计规范](DESIGN.md)

<details>
<summary><b>从源码构建</b></summary>

需要 Visual Studio C++ 生成工具、Rust（stable，`x86_64-pc-windows-msvc`）、Node.js 24 与 WebView2 Runtime。

```powershell
npm.cmd ci
npm.cmd run tauri -- dev
```

打包 Windows 发行文件：

```powershell
npm.cmd run release:windows
```

</details>

## 参与

遇到问题或有想支持的板卡，欢迎在 [Issues](https://github.com/kyrtari/Sylph-IDE/issues) 反馈，开发约定见 [AGENTS.md](AGENTS.md)。如果 Sylph 对你有帮助，欢迎点一颗 Star。

---

<div align="center">
  <sub><b>Sylph</b> 意为风之精灵，呼应 Zephyr 的西风。<br />基于 <a href="LICENSE">Apache License 2.0</a> 开源。</sub>
</div>
