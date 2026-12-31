import { tick } from "svelte";
import type { Documents } from "./documents.svelte";
import type { Layout } from "./layout.svelte";
import { files } from "./sample";
import { tools, type ToolState } from "./tools.svelte";
import type { Workspace } from "./workspace.svelte";

export type Command = {
  title: string;
  shortcut: string;
  run: () => void;
};

export function createCommands({ docs, layout, toolState, search, refresh, ws }: {
  docs: Documents;
  layout: Layout;
  toolState: ToolState;
  search: (names?:boolean,source?:boolean) => void;
  refresh: () => void;
  ws: Workspace;
}): Command[] {
  return [
    { title: "欢迎", shortcut: "", run: () => docs.page("welcome") },
    { title: "打开内置示例", shortcut: "", run: () => docs.open(files[0]) },
    { title: "资源管理器", shortcut: "Ctrl+Shift+E", run: () => layout.showSide("files") },
    { title: "搜索内容", shortcut: "Ctrl+Shift+F", run: () => search() },
    { title: "按文件名打开", shortcut: "Ctrl+P", run: () => search(true) },
    { title: "Zephyr 环境", shortcut: "", run: () => docs.page("environment") },
    { title: "构建配置", shortcut: "", run: () => docs.page("build") },
    ...(ws.desktop ? [
      { title: "转到定义", shortcut:"F12", run: () => void ws.intelligence.navigate() },
      { title: "查找引用", shortcut:"Shift+F12", run: () => void ws.intelligence.navigate(true) },
      { title: "重新启动 clangd", shortcut:"", run: ws.intelligence.restart },
      { title: "打开工程…", shortcut: "Ctrl+K Ctrl+O", run: () => void ws.openProject() },
      { title: "工程根目录 · 新建文件", shortcut:"Ctrl+N", run: () => ws.project ? ws.ask("file") : void ws.openProject() },
      { title: "刷新文件树", shortcut:"", run: ws.refresh },
      { title: "关闭工程", shortcut: "Ctrl+K F", run: () => { if (ws.project) ws.request(""); } },
      { title: "最近工程", shortcut: "Ctrl+R", run: () => docs.page("welcome") },
      { title: "搜索 Zephyr 源码", shortcut: "", run: () => ws.env.source ? search(false,true) : docs.page("environment") },
      { title: "另存为副本", shortcut: "Ctrl+Shift+S", run: () => {
        if(ws.project && docs.current?.scope && !docs.current.readonly) ws.ask("copy","",docs.current);
      } },
      { title: "全部保存", shortcut:"Ctrl+K S", run: () => { void ws.saveAll(); } },
      { title: "构建（增量）", shortcut:"Ctrl+Shift+B", run: () => { void ws.build.run("build"); } },
      { title: "构建并烧录 (Build & Flash)", shortcut:"", run: () => ws.build.run("flash") },
      { title: "切换终端 (PowerShell)", shortcut:"Ctrl+`", run: () => layout.toggleTerminal() },
      { title: "串口监视器", shortcut:"", run: () => layout.openPanel("serial") },
      { title: "调试 · 打开面板", shortcut:"Ctrl+Shift+D", run: ws.debug.reveal },
      { title: "调试 · 连接或继续", shortcut:"F5", run: ws.debug.resume },
      { title: "调试 · 断开", shortcut:"Shift+F5", run: () => void ws.debug.stop() },
      { title: "调试 · 暂停", shortcut:"F6", run: () => void ws.debug.move("pause") },
      { title: "调试 · 切换断点", shortcut:"F9", run: () => void ws.debug.toggle() },
      { title: "调试 · 单步跳过", shortcut:"F10", run: () => void ws.debug.move("next") },
      { title: "调试 · 单步进入", shortcut:"F11", run: () => void ws.debug.move("step") },
      { title: "调试 · 跳出函数", shortcut:"Shift+F11", run: () => void ws.debug.move("finish") },
      { title: "Pristine 构建", shortcut:"", run: () => { void ws.build.run("pristine"); } },
      { title: "清理构建目录", shortcut:"", run: () => { void ws.build.run("clean"); } },
      { title: "停止构建", shortcut:"", run: () => { void ws.build.stop(); } },
    ] : []),
    { title: "显示 Zephyr 工作台", shortcut: "", run: () => layout.showSide("zephyr") },
    { title: "工作台设置", shortcut: "Ctrl+,", run: () => docs.page("settings") },
    { title: "显示运行信息", shortcut: "", run: () => docs.page("runtime") },
    { title: "保存", shortcut: "Ctrl+S", run: () => { void ws.save(); } },
    { title: "关闭当前标签", shortcut: "Ctrl+W", run: () => docs.close() },
    { title: "保留预览标签", shortcut: "Ctrl+K Enter", run: () => docs.keep() },
    { title: "上一个标签", shortcut: "Ctrl+PageUp", run: () => docs.cycle(-1) },
    { title: "下一个标签", shortcut: "Ctrl+PageDown", run: () => docs.cycle(1) },
    { title: "向左移动当前标签", shortcut: "Ctrl+Shift+PageUp", run: () => docs.moveActive(-1) },
    { title: "向右移动当前标签", shortcut: "Ctrl+Shift+PageDown", run: () => docs.moveActive(1) },
    { title: "切换侧边栏", shortcut: "Ctrl+B", run: layout.toggleSidebar },
    { title: "切换输出面板", shortcut: "Ctrl+J", run: layout.toggleOutput },
    { title: "切换右侧栏 · 开发辅助工具", shortcut: "Ctrl+Alt+B", run: layout.toggleTools },
    { title: "切换专注模式", shortcut: "Ctrl+K Z", run: layout.toggleFocus },
    { title: "重新读取 Rust 版本", shortcut: "", run: () => { layout.showOutput(); refresh(); } },
    ...tools.map(tool => ({
      title: "开发辅助工具 · " + tool.title,
      shortcut: "",
      run: () => {
        toolState.reveal(tool.id);
        layout.showTools();
        void tick().then(() => document.querySelector<HTMLButtonElement>("#tool-" + tool.id + " button")?.focus());
      },
    })),
  ];
}
