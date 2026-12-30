# 技术栈与性能原则

[首页](../README.md) · [系统架构](02-architecture.md) · [性能目标与测量](03-acceptance.md#performance)

首版技术栈已确定。优先复用成熟编辑组件和用户现有的 Zephyr 工具链，保留接近 VS Code 的操作习惯，独立分发和运行。

| 层 | 选用技术 | 职责 |
| --- | --- | --- |
| 桌面 | Tauri 2 + [WebView2](https://v2.tauri.app/reference/webview-versions/) | 窗口、权限、前后端通信，复用系统浏览器运行时 |
| 工作台 | Svelte 5 + TypeScript + Vite | 单页界面、布局、交互与状态摘要，Node.js 仅用于开发和打包 |
| 编辑器 | [Monaco Editor](https://github.com/microsoft/monaco-editor#concepts) | 文档模型、撤销栈、查找替换、多光标和 C/C++ 基础高亮 |
| 核心 | Rust | 文件、搜索、环境发现、任务调度、进程与设备管理 |
| 终端与串口 | [xterm.js](https://github.com/xtermjs/xterm.js) + [portable-pty](https://docs.rs/portable-pty/latest/portable_pty/) + [serialport](https://docs.rs/serialport/latest/serialport/) | PowerShell 使用 PTY，串口独立读写 |
| 固件工具 | west、CMake、Ninja、Zephyr SDK、板级 runner | 由 Rust 按[用户选定的路径](02-architecture.md#environment)调用 |
| 固件调试 | 交叉 GDB、GDB/MI、外部 GDB Server | [按需连接本机服务](02-architecture.md#debug)，使用当前构建的 ELF 加载符号 |

Monaco 源自 VS Code，按 MIT 许可提供独立编辑组件。Sylph 不加载 VS Code 扩展宿主。开发版的 C/C++ 语义功能由可选的本机 clangd 结合活动配置的 [编译数据库](https://clangd.llvm.org/design/compile-commands) 提供。

## 性能优化原则

1. **按需加载。** Monaco 的 ESM、Worker 和字体随包离线提供，首次打开代码时加载。只打包需要的语言模块，默认关闭缩略图，不启动无关的 TypeScript 等语言服务。首次打开终端才加载终端视图并创建 PTY。
2. **控制文档数量。** 同一编辑区的标签复用 Editor，每个文件 URI 只建一个 Model，切换时保留光标和撤销栈。最后一个引用关闭后释放 Model、监听器及相关资源。Svelte 不镜像整份文本，击键不跨进程发送全文。
3. **大文件降级。** P2c 在打开时判断，UTF-8 大小达到 2 MiB 或任一行达到 20,000 个 UTF-16 码元就提示简化模式。保留编辑和撤销，暂停语法高亮、折叠、自动换行与部分装饰。阈值为初值，接入本地工程后按实测调整。
4. **避免阻塞界面。** Rust 承担文件搜索、工程扫描和阻塞 I/O。文件树按需展开，源码检索按范围启动、分批返回并支持取消。启动不扫描整盘或整棵 Zephyr 源码树。P6.1 的[后台索引](02-architecture.md#background-index)以当前构建为界，限制并发、复用缓存，允许用户先编辑。
5. **限制日志开销。** 按批传输和刷新，虚拟滚动仅绘制可见行，限制内存缓冲并保留落盘记录。构建日志、终端和串口分流，避免输出挤占输入响应。
6. **持续测量。** 使用同机 Release 版本，分别记录只读示例工作台、加载 Monaco、接入构建日志及完整应用的开销。先定位新增成本，超标时优化并复测。变更技术栈须由用户决定。
