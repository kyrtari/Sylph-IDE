<script lang="ts">
  import { onMount } from "svelte";
  import { Cpu, FolderOpen, Hammer, Lock, SquareTerminal } from "@lucide/svelte";
  import { readBackend, type Backend } from "./services/backend";
  import { guardWindow } from "./services/closeGuard";
  import { createDocuments, type Page } from "./workbench/documents.svelte";
  import { createLayout } from "./workbench/layout.svelte";
  import { createPreferences } from "./workbench/preferences.svelte";
  import { createCommands } from "./workbench/commands";
  import { sample } from "./workbench/sample";
  import Divider from "./workbench/Divider.svelte";
  import Explorer from "./workbench/Explorer.svelte";
  import { createTools } from "./workbench/tools.svelte";
  import { createShortcuts } from "./workbench/shortcuts.svelte";
  import EditorArea from "./workbench/EditorArea.svelte";
  import Welcome from "./workbench/Welcome.svelte";
  import ToolDock from "./workbench/ToolDock.svelte";
  import WorkbenchPage from "./workbench/WorkbenchPage.svelte";
  import Output, { type Entry } from "./workbench/Output.svelte";
  import Palette from "./workbench/Palette.svelte";
  import Discard from "./workbench/Discard.svelte";
  import BuildPage from "./workbench/BuildPage.svelte";
  import EnvironmentPage from "./workbench/EnvironmentPage.svelte";
  import FlashDialog from "./workbench/FlashDialog.svelte";
  import BuildLog from "./workbench/BuildLog.svelte";
  import TrustDialog from "./workbench/TrustDialog.svelte";
  import WorkspaceDialog from "./workbench/WorkspaceDialog.svelte";
  import { createWorkspace } from "./workbench/workspace.svelte";
  import { base } from "./services/workspace";

  const layout = createLayout();
  const prefs = createPreferences();
  const docs = createDocuments();
  const toolState = createTools();
  let backend = $state<Backend>({ state: "pending" });
  let reading = $state(false);
  let entries = $state<Entry[]>([]);
  const ws = createWorkspace(docs,layout,append);
  let palette: { open: () => void };
  let explorer: { search: (names?:boolean,source?:boolean) => void };
  const openPalette = () => palette.open();

  function append(message: string, error = false) {
    const time = new Date().toTimeString().slice(0, 8);
    entries = [...entries.slice(-99), { time, message, error }];
  }

  async function refresh() {
    if (reading) return;
    reading = true;
    backend = await readBackend();
    reading = false;
    if (backend.state === "ready") append(`Rust 核心已响应  ·  Sylph IDE v${backend.version}`);
    if (backend.state === "error") append(backend.message, true);
  }

  onMount(() => {
    append("工作台已启动");
    void refresh();
    void ws.start();
    window.addEventListener("pagehide",ws.remember);
    const guard = guardWindow(docs, message => {
      append(message, true);
      layout.showOutput();
    },ws.remember,()=>docs.saving || ws.loading || ws.env.busy || ws.build.running);
    return ()=>{window.removeEventListener("pagehide",ws.remember);guard();};
  });

  const search = (names=false,source=false) => explorer.search(names,source);
  const commands = createCommands({ docs, layout, toolState, search, refresh, ws });
  const shortcuts = createShortcuts(commands, openPalette, () => {
    if (layout.focused) layout.toggleFocus();
  });
</script>

<svelte:window onkeydown={shortcuts.handle} onblur={shortcuts.cancel} onresize={layout.resizeWindow} />

<div class="shell" inert={ws.loading} style:--left={(layout.sidebar ? layout.leftWidth : 0) + "px"}
  style:--right={(layout.right ? layout.rightWidth : 0) + "px"}>
  <Explorer bind:this={explorer} {docs} {layout} {ws} />
  {#if layout.sidebar}
    <Divider label="侧边栏宽度" edge="left" min={190} max={layout.leftMax}
      value={layout.leftWidth} resize={layout.resizeLeft} />
  {/if}

  <main style:--output={(layout.output ? layout.outputHeight : 0) + "px"}>
    <EditorArea {docs} {layout} {prefs} {ws}>
      {#snippet children(page: Page)}
        {#if page === "welcome"}
          <Welcome {docs} {layout} {ws} />
        {:else if page === "environment"}
          <EnvironmentPage env={ws.env} ws={ws} applied={ws.remember}/>
        {:else if page === "build"}
          <BuildPage build={ws.build} ws={ws} env={ws.env} {docs}/>
        {:else}
          <WorkbenchPage {page} {prefs} {backend} {reading} {refresh}
            close={() => docs.close()} />
        {/if}
      {/snippet}
    </EditorArea>
    {#if layout.output}
      <Divider label="输出高度" edge="bottom" min={80} max={layout.bottomMax}
        value={layout.outputHeight} resize={layout.resizeBottom} />
    {/if}
      <Output {layout} {entries} pending={reading} {refresh} clear={() => entries = []} close={layout.toggleOutput} {ws} />
  </main>

  {#if layout.right}
    <Divider label="右侧面板宽度" edge="right" min={270} max={layout.rightMax}
      value={layout.rightWidth} resize={layout.resizeRight} />
    <ToolDock state={toolState} close={layout.toggleTools} />
  {/if}

  <footer>
    <button title="命令面板 (Ctrl+Shift+P)" onclick={openPalette}><SquareTerminal size={15} /></button>
    <button title="欢迎与最近工程 (Ctrl+R)" onclick={() => docs.page("welcome")}>
      <FolderOpen size={14} />{ws.loading ? "正在打开…" : ws.project ? base(ws.project.root) : docs.current && !docs.current.scope ? sample : "未打开工程"}
    </button>
    {#if ws.project}
      <span title="当前构建配置">
        <Hammer size={14} />{ws.build.current?.name || "构建配置"}
      </span>
      {#if ws.build.programming}
        <span>烧录中，请勿断开</span>
      {:else if ws.build.running}
        <button class="failed" title="停止当前构建任务" onclick={() => void ws.build.stop()}>停止构建</button>
      {:else}
        <button title="开始增量构建 (Ctrl+Shift+B)" disabled={!ws.build.current?.board || !ws.build.current?.app || !ws.build.current?.dir}
          onclick={() => void ws.build.run("build")}>构建</button>
        <button title="先构建并核验，再确认烧录" disabled={!ws.build.current?.board || !ws.build.current?.app || !ws.build.current?.dir}
          onclick={() => ws.build.run("flash")}>Flash</button>
      {/if}
    {/if}
    {#if shortcuts.pending}
      <span role="status">已按 Ctrl+K，等待下一键…</span>
    {:else if layout.focused}
      <button onclick={layout.toggleFocus}>退出专注模式 (Esc)</button>
    {/if}
    <div class="spacer"></div>
    {#if docs.current}
      {#if !docs.current.scope}<span title="示例修改不会保存到磁盘"><Lock size={12} />仅内存</span>
      {:else if docs.current.readonly}<span title={docs.current.readonly}><Lock size={12}/>只读</span>
      {:else if docs.saving}<span>保存中…</span>{/if}
      <span>行 {docs.line}，列 {docs.column}</span>
      <span>{docs.current.bom?"UTF-8 BOM":"UTF-8"}</span>
      <span>{docs.current.eol}</span>
      <span>{docs.current.language}</span>
    {/if}
    <button class={{ failed: backend.state === "error" }} onclick={() => docs.page("runtime")} title="查看运行信息">
      <Cpu size={14} />
      {#if backend.state === "ready"}Rust 核心 v{backend.version}
      {:else if backend.state === "error"}读取失败 · 查看详情
      {:else}连接 Rust 核心…{/if}
    </button>
  </footer>
</div>

<Palette bind:this={palette} {commands} />
{#if docs.pending}<Discard {docs} {ws} />{/if}
{#if ws.prompt || ws.conflict}
  {#key ws.prompt ?? ws.conflict}<WorkspaceDialog {ws}/>{/key}
{/if}
{#if ws.build.confirmation}<FlashDialog build={ws.build} task={ws.build.confirmation} />{/if}
{#if ws.build.fullLog}<BuildLog build={ws.build} />{/if}
{#if ws.trustOpen}<TrustDialog {ws}/>{/if}

<style>
  .shell {
    height: 100vh;
    display: grid;
    grid-template-columns: 46px var(--left) 0 minmax(0, 1fr) 0 var(--right);
    grid-template-rows: minmax(0, 1fr) 23px;
    overflow: hidden;
  }
  main {
    grid-area: 1/4;
    min-width: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr) 0 var(--output);
  }
  footer { grid-area: 2/1/3/-1; display: flex; background: var(--status); color: white; padding-right: 5px; font-size: 12px; white-space: nowrap; }
  footer button, footer span { display: flex; align-items: center; gap: 6px; padding-inline: 9px; }
  footer button:first-child { width: 46px; justify-content: center; background: #0002; }
  footer button:hover:not(:disabled) { background: #ffffff29; }
  .spacer { flex: 1; }
  .failed { background: #9d321f; }
</style>
