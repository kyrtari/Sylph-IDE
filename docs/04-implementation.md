# Windows 开发准备与实施计划

[首页](../README.md) · [技术栈](01-technology.md) · [架构](02-architecture.md) · [验收用例](03-acceptance.md)

**P0 工具链已安装，下一步为 P1 桌面骨架。** 用户已确认完成安装。本机可见 Rust stable MSVC、MSVC x64 编译器和链接器、Windows SDK。尚无应用源码，首次编译、链接与运行待 P1 由用户验证。

## 开发工具链

| 顺序 | 工具 | 配置要求 |
| --- | --- | --- |
| 1 | [Build Tools for Visual Studio](https://visualstudio.microsoft.com/downloads/) | 选择“使用 C++ 的桌面开发”，保留 MSVC x64/x86 构建工具及一个 Windows 10 或 11 SDK。可只装 Build Tools。已有 MinGW 可保留 |
| 2 | [Rustup x64](https://rust-lang.org/tools/install/) | 选择 stable 和 `x86_64-pc-windows-msvc`，随附 rustc 和 Cargo。安装后重新打开 PowerShell |
| 3 | [Node.js](https://nodejs.org/en/download) 和 npm | 使用 Node.js 24 和随附的 npm，管理前端开发依赖 |
| 4 | [WebView2 Runtime](https://v2.tauri.app/start/prerequisites/) | 系统已安装时直接复用。缺失时安装 Evergreen Runtime |
| 5 | Git | 用于源码版本管理 |

采用 npm 和 Cargo。P1 在项目内声明 [Tauri CLI](https://v2.tauri.app/reference/cli/)、前端库和 Rust 依赖，维护 `package-lock.json` 与 `Cargo.lock`。无需单独全局安装 Tauri、Svelte、Vite 或 Monaco。

桌面程序使用 MSVC 工具链。固件联调需要的 Python 虚拟环境、west、CMake、Ninja、SDK 和 STM32CubeProgrammer 可在 [Zephyr 环境设置](02-architecture.md#environment)中分别指定。ST-LINK 驱动由系统管理。P1 不依赖这些工具。clangd 留到后续开发。

Rust 安装后若旧终端找不到 Cargo，重新打开终端或重启其宿主应用以刷新 PATH。自定义安装的 MSVC 可直接在安装位置核对 x64 的 `cl.exe` 和 `link.exe`，无需依赖固定位置的 `vswhere.exe`。

## 实施顺序

每一步由 AI 交付实现和可复现的操作说明，用户运行并反馈。Svelte 按功能拆分视图，Tauri 命令转发给 Rust 模块。各模块独立交付，先用样例数据或模拟进程验证，再连接真实工具。复用[验收用例编号](03-acceptance.md)，早期只检查已实现部分，最后统一复测。

| 阶段 | 实现内容 | 用户验证 |
| --- | --- | --- |
| P1 桌面骨架 | 初始化 Tauri 2、Svelte 5、TypeScript、Vite 和 Rust。做单窗口、面板布局、状态栏及一条读取版本的 IPC 调用 | 能启动开发版，打包并离线打开 Release，看到后端版本。记下空工作台体积和空闲占用 |
| P2 编辑器 | 接入本地 Monaco 与 Worker，先用内存 C 文档实现编辑、标签切换、资源释放和大文件简化模式 | 检查 D1 的输入、撤销、切换与中文组合输入，比较相对 P1 的新增占用 |
| P3 文件与工程 | Rust 工程根校验、按需文件树、保存冲突与编码保护，恢复上次工程 | D1、D2 和 E3 的文件部分。测首次可编辑时间、输入响应与空闲占用 |
| P4a 环境设置 | 命名环境、逐项路径输入与目录选择、持久化、手动与自动解析。每种工具独立校验 | E2、E4、E5 的设置和错误处理部分 |
| P4b 源码检索 | 接入独立源码根，支持目录浏览、文件名与内容搜索、定位、取消及切换 | E6，不依赖可用的构建工具 |
| P4c 环境联调 | 生成子进程环境快照，接入 west 探测、板卡列表及工程配置绑定 | E1–E3、E7 和 B1 的配置部分 |
| P5 Build | 启动 west、日志分流、诊断跳转、取消和产物核对，提供模拟日志源 | B2–B4 的构建部分，核对 E1、E3–E5、E7 的实际工具与缓存。检查编译失败和取消后能重试 |
| P6 终端与串口 | 先交付 PowerShell PTY，再交付 COM 口监视器，两项分别验证 | T1、S1，核对 E5、E7 的终端环境，复测并发日志、键盘响应与资源释放 |
| P7 Flash | 先用模拟 runner 验证烧录前检查、失败处理和禁止误刷，再接入实际 runner | 核对自选烧录工具路径和 E7。B3、B4 与 F1 全部通过后才进入实板写入 |
| P8 整体验收 | 整理 Release 安装包、性能测量入口和实板复现步骤，按反馈修复 | 在 MiniECU 副本上完成 H1 双标记闭环，复测全部功能与[性能目标](03-acceptance.md#performance) |

每次反馈只需阶段编号、实际现象和首条错误附近的输出。性能与实板验收另外保留测量数据和关键日志位置。
