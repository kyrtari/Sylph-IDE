# Windows 开发准备与实施计划

[首页](../README.md) · [技术栈](01-technology.md) · [架构](02-architecture.md) · [验收用例](03-acceptance.md)

**P5.1 · [v0.2.0-alpha.1](https://github.com/kyrtari/Sylph-IDE/releases/tag/v0.2.0-alpha.1) 是首个 Windows x64 公开预发布版本。** 提供安装包、免安装包和 SHA-256 校验文件。验证范围见[发布检查](03-acceptance.md#alpha)。

## 开发工具链

| 顺序 | 工具 | 配置要求 |
| --- | --- | --- |
| 1 | [Build Tools for Visual Studio](https://visualstudio.microsoft.com/downloads/) | 选择“使用 C++ 的桌面开发”，保留 MSVC x64/x86 构建工具及一个 Windows 10 或 11 SDK。可只装 Build Tools。已有 MinGW 可保留 |
| 2 | [Rustup x64](https://rust-lang.org/tools/install/) | 选择 stable 和 `x86_64-pc-windows-msvc`，随附 rustc 和 Cargo。安装后重新打开 PowerShell |
| 3 | [Node.js](https://nodejs.org/en/download) 和 npm | 使用 Node.js 24 和随附的 npm，管理前端开发依赖 |
| 4 | [WebView2 Runtime](https://v2.tauri.app/start/prerequisites/) | 系统已安装时直接复用。缺失时安装 Evergreen Runtime |
| 5 | Git | 用于源码版本管理 |

使用 npm 和 Cargo，项目内声明 [Tauri CLI](https://v2.tauri.app/reference/cli/)、前端库和 Rust 依赖，维护 `package-lock.json` 与 `src-tauri/Cargo.lock`。无需单独全局安装 Tauri、Svelte、Vite 或 Monaco。

桌面程序使用 MSVC 工具链。固件联调需要的 Python 虚拟环境、west、CMake、Ninja、SDK 和 STM32CubeProgrammer 可在 [Zephyr 环境设置](02-architecture.md#environment)中分别指定。ST-LINK 驱动由系统管理。P1 不依赖这些工具。clangd 留到后续开发。

Rust 安装后若旧终端找不到 Cargo，重新打开终端或重启其宿主应用以刷新 PATH。自定义安装的 MSVC 可直接在安装位置核对 x64 的 `cl.exe` 和 `link.exe`，无需依赖固定位置的 `vswhere.exe`。

## 实施顺序

AI 按已授权范围执行构建与测试并汇报结果，用户审核和阶段验收。Svelte 按功能拆分视图，Tauri 命令转发给 Rust 模块。各模块独立交付，先用样例数据或模拟进程验证，再连接真实工具。复用[验收用例编号](03-acceptance.md)，早期只检查已实现部分，最后统一复测。

| 阶段 | 实现内容 | 验证范围 |
| --- | --- | --- |
| P1–P2 工作台 | 已接入按需加载的 Monaco、文档模型、预览与保留、关闭保护及右栏框架 | [工作台和编辑器回归](03-acceptance.md#p2b) |
| P3 真实工程与开发环境 | 单工程文件树、读写与冲突保护、最近工程与会话恢复、手选命名环境及静态校验、Zephyr 源码浏览和检索 | W4、D1–D2、E3–E6 的文件与路径部分。切换、重启、外部修改和隔离副本验证 |
| P4 编译构建 | 环境进程探测、板卡与构建配置、Build / Pristine / Clean / Stop、日志诊断跳转、产物及基础 Flash / RAM 统计 | E1–E7 的进程部分、B1–B4。构建 MiniECU，定位错误并重试。清理只针对核验过的构建目录 |
| P5 设备联调 | Flash、Build & Flash、PowerShell PTY、串口收发与日志 | T1、S1、F0–F1、H1。模拟 runner 验证误刷保护，实板验证 MiniECU |
| P5.1 首版候选 | 固定预发布版本、打包、第三方声明、SHA-256 | 核对两份发行文件、隔离启动、回归与性能抽测 |
| P6 智能编辑与辅助 | clangd 补全、跳转、引用与诊断，分批接入[右栏工具](02-architecture.md#tools) | 使用当前构建配置验证跳转和查询结果 |
| P7 调试与正式发布 | GDB、断点、寄存器与调用栈，异常恢复、性能调优、安装包 | 整体复测与[性能预算](03-acceptance.md#performance)，发布稳定版 |

可选工具下载和安装、更多操作系统支持放在稳定版之后。

## Windows x64 候选包

在仓库根目录使用上表工具链和 Windows 自带的 `tar.exe`。先按 README 准备依赖。首次打包可能需要联网获取 Cargo 依赖和 Tauri 的 NSIS 工具。

```powershell
npm.cmd run release:windows
node tests/release.mjs
```

第一条命令核对 npm 和 Cargo 版本与锁文件，构建 Release，从 Vite 和 Cargo 依赖生成第三方声明，再将免安装 ZIP、NSIS 安装包与 `SHA256SUMS.txt` 放到 `target/releases/v<版本号>/`。第二条命令需 PATH 中可用的 7-Zip，用隔离的 WebView2 配置验证两份包内程序。发布时只选同一次打包的三个输出文件，重新构建后需重新核对。

预发布时先确认候选包、已知限制和[验收范围](03-acceptance.md#alpha)。标签指向对应源码提交，发布前核对 GitHub 草稿中三个附件的 SHA-256。
