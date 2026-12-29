<p align="center">
  <img src="./assets/sylph.png" width="88" height="88" alt="">
</p>

<h1 align="center">Sylph IDE</h1>

<p align="center">
  <strong>Light as air. Close to the metal.</strong><br>
  一款为 Zephyr RTOS 打造的轻量级开源 IDE
</p>

<p align="center">
  <a href="https://github.com/kyrtari/Sylph-IDE/releases"><strong>Windows x64 发行版</strong></a> ·
  <a href="#快速上手">快速上手</a> ·
  <a href="https://github.com/kyrtari/Sylph-IDE/issues">反馈问题</a>
</p>

在 Sylph 里，你可以一边改代码，一边看开发板发回的串口消息。平时用 `west build` 编译的工程可以直接打开，源码和工具链都留在原来的地方。

![Sylph 深色工作台，左侧是 hello_sylph 工程，中间是 main.c，右侧是串口监视器](./assets/workbench.png)

## 快速上手

Sylph 在 Windows x64 上独立运行，无需安装 VS Code 或插件。可在 [GitHub Releases](https://github.com/kyrtari/Sylph-IDE/releases) 查看版本和下载文件。

- **安装包**（`*-setup.exe`）适合日常使用。缺少 WebView2 时，安装程序会尝试联网获取。
- **免安装包**（`*_x64.zip`）适合已安装 WebView2 的电脑。解压后直接运行 `sylph-ide.exe`。

手边没有开发板也可以先试试。在欢迎页打开内置示例 [hello_sylph](samples/hello_sylph)，按 `Ctrl+Shift+F` 搜索 `Heartbeat`，就能找到每秒打印一次计数的那行代码。示例无需安装 Zephyr，改动只保存在内存中。

### 打开自己的工程

编译和烧录会用到你本机的 Zephyr 源码、SDK 和工具链。这些需要单独准备。

1. **打开工程。** 在欢迎页选中工程文件夹。确认工程来源可信后，再允许 Sylph 运行本地工具。
2. **选好环境。** 打开左侧的「Zephyr 环境」，指定 West 工作区、Zephyr 源码、SDK 和 Python 虚拟环境，按需选择 west、CMake 和 Ninja，点击「保存并应用」。
3. **编译应用。** 在「构建配置」里选择环境和目标板，填写应用目录和独立的构建目录，保存后按 `Ctrl+Shift+B`。如果应用就在工程根目录，应用目录填 `.` 即可。

### 从一行代码到串口输出

怎么知道板子上跑的是刚改过的程序？试着在启动消息里加上 `boot-42`。

保存后点击顶部的「烧录」。Sylph 会先做一次增量构建。如果编译失败，烧录就此停止，旧固件不会被误刷。点击构建日志中带行号的报错，可以直接回到出错的地方。

构建成功后，核对目标板、固件和烧录器，确保只连接了目标板，再点击「确认烧录」。写入完成后，打开「串口」，选择端口和固件使用的波特率，连接并复位开发板。看到 `boot-42`，你就知道这次改动生效了。

> 目前烧录仅支持 **STM32CubeProgrammer 的标准 SWD 配置**。请先在「Zephyr 环境」里指定它的路径。我们用 MiniECU 工程在 **NUCLEO-G474RE** 上完成了[实板验证](docs/03-acceptance.md#p5-results)，其他板卡尚未验证。

## 几个顺手的用法

- **只想读驱动源码？** 在「Zephyr 环境」里只填源码目录，就能把搜索范围切换到「Zephyr 源码」。源码以只读方式打开，可以放心翻阅。
- **两个工程用不同的 SDK？** 给每套环境起个名字，在各自的构建配置里选好。切换工程时无需改系统 PATH，也不用把源码和工具搬到同一个盘。
- **习惯在终端里工作？** 打开内置 PowerShell，就能在当前构建环境里运行熟悉的命令。按 `Ctrl+J` 收起面板，终端和串口会保持连接。

Sylph 一次打开一个工程。退出时保留工程，下次启动就能回到上次编辑的位置。按 `Ctrl+,` 可以切换深浅主题，也可以更改构建和烧录日志的保存目录。

## 反馈与参与

遇到问题，或有一块希望 Sylph 支持的开发板？欢迎[提一个 Issue](https://github.com/kyrtari/Sylph-IDE/issues)。告诉我们你用的板卡、Zephyr 版本，以及在哪一步遇到了问题。如果附上日志，记得隐去私人路径和项目名。

<details>
<summary>从源码运行 Sylph</summary>

按[开发指南](docs/04-implementation.md)准备好 Windows 开发工具，在仓库根目录打开 PowerShell，依次运行以下命令。

```powershell
npm.cmd ci
npm.cmd run tauri -- dev
```

[技术选型](docs/01-technology.md) · [系统架构](docs/02-architecture.md) · [测试与性能](docs/03-acceptance.md) · [协作约定](AGENTS.md)

</details>

---

Sylph 意为风之精灵，呼应 Zephyr 的西风。项目采用 [Apache License 2.0](LICENSE)。
