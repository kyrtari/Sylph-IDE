<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import {
    ChevronDown, CircuitBoard, Copy, Cpu, FolderClosed, Hammer, Minus,
    PanelBottom, PanelLeft, PanelRight, Square, X, Zap,
  } from "@lucide/svelte";
  import logo from "../../assets/sylph.png";
  import { base, disk } from "../services/workspace";
  import type { Workspace } from "./workspace.svelte";
  import type { Documents } from "./documents.svelte";
  import type { Layout } from "./layout.svelte";

  let { ws, docs, layout, editBoard }: { editBoard: () => void; ws: Workspace; docs: Documents; layout: Layout } = $props();
  const build = $derived(ws.build);
  const config = $derived(build.current);
  const busy = $derived(build.running || build.validating || build.probing);
  const reason = $derived(!ws.project ? "请先打开工程" : build.edited ? "请先保存或还原构建配置"
    : ws.debug.active ? "请先断开调试"
    : busy ? "任务进行中" : !config?.app || !config.board || !config.dir ? "请先填写构建配置" : "");
  const appWindow = disk.desktop ? getCurrentWindow() : null;
  let maximized = $state(false);

  onMount(() => {
    if (!appWindow) return;
    const update = () => void appWindow.isMaximized().then(value => maximized = value).catch(console.warn);
    update();
    window.addEventListener("resize", update);
    return () => window.removeEventListener("resize", update);
  });
</script>

<header data-tauri-drag-region="deep">
  <div class="identity" inert={ws.loading}>
    <div class="brand"><img src={logo} width="30" height="30" alt="" draggable="false" /><strong>Sylph</strong></div>
    <button class="project" title={ws.project ? "欢迎与最近工程 (Ctrl+R)" : "打开工程 (Ctrl+K Ctrl+O)"}
      onclick={() => ws.project ? docs.page("welcome") : void ws.openProject()}>
      <FolderClosed size={16} color="var(--accent)" />
      <span>{ws.loading ? "正在打开…" : ws.project ? base(ws.project.root) : "未打开工程"}</span>
      {#if ws.project}<ChevronDown size={13}/>{/if}
    </button>
  </div>
  <div class="build" inert={ws.loading} role="group" aria-label="构建工具栏">
    {#if ws.project && config}
      <button class="board" title={"编辑板目标 · " + config.board} disabled={busy} onclick={editBoard}>
        <CircuitBoard size={17}/><span>{config.board || "选择板卡"}</span><ChevronDown size={13}/>
      </button>
      <label title={build.edited ? "请先保存或还原改动" : config.name}>
        <Cpu size={16} color="var(--accent)"/>
        <select aria-label="当前构建配置" value={config.name} disabled={busy || build.edited}
          onchange={event => build.select(event.currentTarget.value)}>
          {#each build.configs as item}
            <option value={item.name}>{item.name}</option>
          {/each}
        </select>
      </label>
    {/if}
    {#if build.programming}
      <strong role="status">烧录中，请勿断开</strong>
    {:else if build.running}
      <button class="stop" onclick={() => void build.stop()}><Square size={14}/>停止构建</button>
    {:else if build.edited}
      <button class="primary" onclick={() => docs.page("build")}>配置未保存</button>
    {:else}
      <button class="primary" aria-label="构建" disabled={!!reason} title={reason || "增量构建 (Ctrl+Shift+B)"}
        onclick={() => build.run("build")}><Hammer size={16}/><b>构建</b></button>
      <button class="flash" aria-label="烧录" disabled={!!reason} title={reason || "先增量构建并核验，再确认烧录"}
        onclick={() => build.run("flash")}><Zap size={16}/><b>烧录</b></button>
    {/if}
  </div>
  <div class="end">
    <div class="tools" role="group" aria-label="面板布局">
      <button onclick={layout.toggleSidebar} title="切换侧边栏 (Ctrl+B)" aria-pressed={layout.sidebar}><PanelLeft /></button>
      <button onclick={layout.toggleOutput} title="切换输出面板 (Ctrl+J)" aria-pressed={layout.output}><PanelBottom /></button>
      <button onclick={layout.toggleTools} title="开发辅助工具 (Ctrl+Alt+B)" aria-pressed={layout.tools}><PanelRight /></button>
    </div>
    {#if appWindow}
      <div class="window">
        <button title="最小化" onclick={() => appWindow?.minimize()}><Minus size={14}/></button>
        <button title={maximized ? "还原" : "最大化"} onclick={() => appWindow?.toggleMaximize()}>
          {#if maximized}<Copy size={13}/>{:else}<Square size={13}/>{/if}
        </button>
        <button class="close" title="关闭窗口" onclick={() => appWindow?.close()}><X size={16}/></button>
      </div>
    {/if}
  </div>
</header>

<style>
  header {
    display: grid; grid-template-columns: minmax(0,1fr) auto minmax(0,1fr); align-items:center;
    background:var(--chrome); height:49px; border-bottom:1px solid var(--line); padding-left:10px;
  }
  div, button, label { display:flex; align-items:center; min-width:0; gap:7px; }
  .brand { font-size:16px; gap:5px; flex:none; }
  .identity { margin-right:12px; gap:12px; }
  .brand::after, label::before, .window::before { content:""; height:18px; width:1px; background:var(--border); flex:none; margin-left:8px; }
  span { overflow:hidden; text-overflow:ellipsis; }
  button { padding:0 8px; height:30px; }
  .build { gap:9px; }
  .board { max-width:clamp(124px,16vw,270px); }
  label::before { margin:0 8px 0 0; }
  select { width:auto; max-width:clamp(95px,12vw,216px); background:transparent; border-color:transparent; padding:4px 0; cursor:pointer; }
  option { background:var(--field); color:var(--text); }
  select:hover { background:var(--hover); }
  .primary, .flash, .stop { padding:0 15px; border-radius:var(--radius-lg); }
  .primary { margin-left:9px; }
  .flash { border:1px solid var(--border); }
  .flash:hover:not(:disabled), .stop:hover:not(:disabled) { background: var(--selection); }
  b { font-weight:500; }
  .stop { border:1px solid currentColor; color:var(--error); }
  .end { justify-self:end; }
  .tools { gap:3px; }
  .tools button { padding:6px; }
  .window { gap:0; }
  .window::before { margin:0 6px 0 0; }
  .window button { justify-content:center; width:45px; height:48px; border-radius:0; }
  .window .close:hover { background: var(--window-close); color:white; }
  @media(max-width:1140px){
    header {grid-template-columns:minmax(0,1fr) auto auto; column-gap:12px;}
    .brand strong { display:none; }
    .brand::after { margin:0; }
    .identity, .build, .end { gap:4px; }
    .window button {width:39px}
  }
  @media(max-width:940px){
    b {display:none}
    .primary,.flash { padding:0 9px; }
    .board {max-width:140px;gap:4px;padding-inline:4px}
    .tools {gap:0}
    .window button {width:34px}
    header {column-gap:4px}
    .project {padding-inline:3px}
    .identity { margin-right:4px }
  }
</style>
