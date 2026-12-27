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
  <a href="docs/03-acceptance.md">验收标准</a>
</p>

> **项目状态 · 设计阶段**  
> 当前仓库包含设计文档和项目图标。下一步是搭建 Windows x64 桌面工作台，暂时没有可运行的应用或安装包。

## 为什么做 Sylph

如果你的工程已经能用 `west build` 构建，打开 IDE 后也应该能沿用原来的目录、工具和命令。

应用工程和 Zephyr 源码可以放在不同的盘里，电脑上也可能同时装着两版 CMake。Sylph 的设计从三个问题出发。

- 我正在读的驱动源码，和编译器用的是同一份吗？
- 点击 Build 时，实际调用了哪个 Python、CMake 和 SDK？
- 板子上运行的，确实是我刚改过的固件吗？

Sylph 意为风之精灵，呼应 Zephyr 的西风。

## 从源码到开发板

### 沿用你自己的开发环境

首版计划支持逐项配置 west 工作区、Zephyr 源码、SDK、Python 虚拟环境、west、CMake、Ninja 和烧录工具。可以粘贴路径、浏览选择，也可以只填需要指定的几项，其余交给 Sylph 查找。

| 想做的事 | Sylph 的设计 |
| --- | --- |
| 翻看 Zephyr 驱动实现 | 只选源码目录就能浏览、搜索和定位到行，无需先配置编译器 |
| 用指定版本的 CMake | 手动选择优先。路径失效时指出问题，避免悄悄换成 PATH 中的另一版 |
| 在两个工程间切换 SDK | 保存多套命名环境，让构建配置引用各自的环境。无需搬动文件或修改系统 PATH |
| 从终端复现一次构建 | 查看本轮工作目录、实际工具路径和命令，用相同环境打开 PowerShell |

### 用一次真实的固件改动验收

首个测试对象是运行在 **NUCLEO-G474RE** 上的 **MiniECU ECU A**。我们会用一条启动消息，验证从编辑器到开发板的整条路径。

1. **编辑**　打开 `firmware/ecu_a/src/main.c`，给启动消息加上本次独有的标记。
2. **构建**　选择 `nucleo_g474re`，运行 `west build`。在实时日志里点击编译错误，回到对应的源文件和行。
3. **烧录**　点击 Flash，核对本轮构建的板卡和镜像。即使磁盘上还留着上次的 HEX，编译失败也必须阻止烧录。
4. **验证**　打开 ST-LINK 虚拟串口并复位开发板，在新输出中找到刚写的标记。换一个标记再做一次，确认板上程序确实更新了。

## 怎样衡量轻量

首版在 Windows x64 上使用 Tauri 2 和系统 WebView2。Svelte 5 与 TypeScript 负责工作台，Monaco Editor 负责代码编辑，Rust 管理文件、进程和设备。构建与烧录复用 west、CMake、Ninja 和现有工具链。

我们会从空工作台开始，逐步测量接入各模块后的开销。启动计时一直持续到编辑器显示第一个输入字符。统计内存时会计入 WebView2 子进程，测量编辑延迟时还会模拟编译日志持续刷屏的场景。

[性能预算与测量方法](docs/03-acceptance.md#performance)已列出，目前还没有实测成绩。

## 开发路线

| 阶段 | 交付目标 |
| --- | --- |
| P1–P3 · 桌面与编辑 | 窗口布局、代码编辑、工程树、文件保存与冲突保护 |
| P4 · Zephyr 环境 | 独立配置工具路径、检索外部源码、选择开发板 |
| P5–P7 · 工具联调 | 构建与诊断、交互终端、串口监视器、烧录保护 |
| P8 · 实板验收 | 在 MiniECU 上完成两轮固件验证，复测完整应用性能 |

后续再加入 clangd 语义补全与跳转、Kconfig 和 Devicetree 专用工具、GDB 调试及 Flash/RAM 分析。

## 参与设计

如果你也在用 Zephyr，欢迎通过 Issues 分享一个具体的开发场景。写明你的系统、开发板、工程与工具链如何分布，以及哪一步最费时间。路径中的用户名和私有项目名可以替换成示例值。

开发前请阅读[实施计划](docs/04-implementation.md)和[协作约定](AGENTS.md)。项目计划开源，许可证尚未确定。
