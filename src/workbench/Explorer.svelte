<script lang="ts">
  import { tick } from "svelte";
  import {
    ChevronRight, Cpu, Files, Folder, FolderOpen, House, Info, Keyboard, Package,
    Search, Settings, SquareTerminal, Wrench, SlidersHorizontal,
  } from "@lucide/svelte";
  import logo from "../../assets/sylph.png";
  import { files, sample } from "./sample";
  import type { Documents } from "./documents.svelte";
  import type { Layout, SideView } from "./layout.svelte";
  import FileIcon from "./FileIcon.svelte";

  import FolderTree from "./Folder.svelte";
  import SearchView from "./SearchView.svelte";
  import type { Workspace } from "./workspace.svelte";

  let { layout, docs, palette, ws }: {
    ws: Workspace;
    layout: Layout;
    docs: Documents;
    palette: () => void;
  } = $props();

  const names = { files: "资源管理器", search: "搜索", zephyr: "Zephyr 工作台" };
  let view = $state<SearchView>();
  let filters = $state({query:"",names:false,source:false});
  let rootOpen = $state(true);
  let srcOpen = $state(true);

  function select(view: SideView) {
    if (layout.sidebar && layout.side === view) layout.toggleSidebar();
    else layout.showSide(view);
  }

  export function search(names=false,source=false) {
    filters.names=names;
    filters.source=source;
    layout.showSide("search");
    void tick().then(() => view?.focus());
  }
</script>

{#snippet arrow(open: boolean)}
  <span class={["arrow", { expanded: open }]}><ChevronRight size={14} /></span>
{/snippet}

{#snippet tree()}
  <button class="row" onclick={() => rootOpen = !rootOpen} aria-expanded={rootOpen}>
    {@render arrow(rootOpen)}
    <FolderOpen size={15} color="var(--folder)" />{sample}<small>示例</small>
  </button>
  {#if rootOpen}
    <button class="row nested" aria-expanded={srcOpen} onclick={() => srcOpen = !srcOpen}>
      {@render arrow(srcOpen)}
      <Folder size={15} color="var(--folder)" />src
    </button>
    {#each files as file}
      {#if file !== files[0] || srcOpen}
        <button class={["row file", { inside: file === files[0] }]}
          aria-current={docs.current === file ? "page" : undefined}
          onclick={(e) => e.detail === 1 ? docs.peek(file) : docs.open(file)}>
          <FileIcon name={file.name} />{file.name}
        </button>
      {/if}
    {/each}
  {/if}
{/snippet}

<nav aria-label="活动栏">
  <button title="资源管理器 (Ctrl+Shift+E)" aria-pressed={layout.sidebar && layout.side === "files"} onclick={() => select("files")}><Files /></button>
  <button title="搜索 (Ctrl+Shift+F)" aria-pressed={layout.sidebar && layout.side === "search"}
    onclick={() => layout.sidebar && layout.side === "search" ? layout.toggleSidebar() : search()}><Search /></button>
  <button title="Zephyr 工作台" aria-pressed={layout.sidebar && layout.side === "zephyr"} onclick={() => select("zephyr")}><img src={logo} alt="Zephyr 工作台" /></button>
  <button title="输出面板 (Ctrl+J)" aria-pressed={layout.output} onclick={layout.toggleOutput}><SquareTerminal /></button>
  <div class="spacer"></div>
  <button title="运行信息" onclick={() => docs.page("runtime")}><Info /></button>
  <button title="工作台设置 (Ctrl+,)" onclick={() => docs.page("settings")}><Settings /></button>
</nav>

{#if layout.sidebar}
  <aside aria-label={names[layout.side]}>
    <header>
      {names[layout.side]}
      <div class="tools">
        <button title="命令面板 (Ctrl+Shift+P)" onclick={palette}><Keyboard /></button>
      </div>
    </header>
    {#if layout.side === "search"}
      <SearchView {ws} {docs} bind:filters bind:this={view}/>
    {:else}
      {#if layout.side === "zephyr"}
        <details open>
          <summary>工作台</summary>
          <button class="row action" aria-current={docs.active?.id === "welcome" ? "page" : undefined} onclick={() => docs.page("welcome")}><House size={15} />欢迎</button>
          <button class="row action" aria-current={docs.active?.id === "settings" ? "page" : undefined} onclick={() => docs.page("settings")}><Wrench size={15} />工作台设置</button>
          <button class="row action" aria-current={docs.active?.id === "environment" ? "page" : undefined} onclick={() => docs.page("environment")}><SlidersHorizontal size={15}/>Zephyr 环境</button>
          {#if ws.desktop}<button class="row action" onclick={() => ws.ask("project")}><FolderOpen size={15}/>打开工程…</button>{/if}
          <button class="row action" onclick={palette}><Keyboard size={15} />命令面板</button>
          <button class="row action" aria-current={docs.active?.id === "runtime" ? "page" : undefined} onclick={() => docs.page("runtime")}><Cpu size={15} />运行信息</button>
        </details>
      {/if}
      <details open>
        <summary>{layout.side === "files" ? (ws.project ? "工程" : "内置示例") : "应用程序"}</summary>
        {#if ws.project}
          {#key ws.project.root}<FolderTree {ws} {docs} scope={ws.project}/>{/key}
          <button class="row action muted" onclick={()=>ws.request("")}>关闭工程</button>
        {:else}{@render tree()}{/if}
      </details>
      {#if ws.env.source}
        <details open>
          <summary>Zephyr 源码</summary>
          <button class="row action" onclick={()=>search(false,true)}><Search size={14}/>搜索源码</button>
          {#key ws.env.source.root}<FolderTree {ws} {docs} scope={ws.env.source}/>{/key}
        </details>
      {/if}
      {#if layout.side === "zephyr"}
        <details open>
          <summary>West 工作区</summary>
          <button class="row action muted" title={ws.env.checks.workspace?.path ?? ""} onclick={()=>docs.page("environment")}><Folder size={15} />{ws.env.checks.workspace?.path?.split(/[\\/]/).pop() ?? "未关联工作区"}</button>
        </details>
        <details open>
          <summary>工具链</summary>
          <button class="row action muted" title={ws.env.checks.sdk?.path ?? ""} onclick={()=>docs.page("environment")}><Package size={15} />{ws.env.current?.name ?? "Zephyr SDK"} <small>{ws.env.checks.sdk?.path ? ws.env.checks.sdk.message : "未配置"}</small></button>
        </details>
      {/if}
    {/if}
  </aside>
{/if}

<style>
  nav { grid-area: 1/1; display: flex; flex-direction: column; align-items: stretch; background: var(--rail); color: var(--soft); border-right: 1px solid var(--line); }
  nav button { height: 45px; justify-content: center; }
  nav button[aria-pressed="true"] { color: var(--text); }
  nav button:nth-child(-n+3)[aria-pressed="true"] { box-shadow: inset 2px 0 var(--accent); background: var(--hover); }
  nav img { width: 32px; height: 32px; }
  .spacer { flex: 1; }
  aside { grid-area: 1/2; overflow: auto; background: var(--panel); border-right: 1px solid var(--line); }
  header { padding: 0 8px 0 16px; height: 34px; display: flex; align-items: center; font-size: 12px; }
  details { border-top: 1px solid var(--line); }
  details[open] { padding-bottom: 16px; }
  summary { display: flex; align-items: center; cursor: pointer; font-size: 12px; font-weight: 600; height: 25px; gap: 7px; padding-left: 10px; }
  summary::before { content: ""; width: 6px; height: 6px; border: solid currentColor; border-width: 0 1px 1px 0; transform: rotate(-45deg); }
  details[open] summary::before { transform: translateY(-2px) rotate(45deg); }
  .row { display: flex; align-items: center; width: 100%; gap: 6px; padding: 0 9px; line-height: 23px; white-space: nowrap; }
  .row[aria-current="page"] { background: var(--selection); color: var(--text); }
  .row.action { padding-left: 23px; }
  .nested { padding-left: 24px; }
  .file { padding-left: 44px; }
  .inside { padding-left: 60px; }
  .arrow { display: inline-flex; }
  .expanded { transform: rotate(90deg); }
  small { color: var(--muted); font-size: 12px; }
  .row small { margin-left: auto; }
</style>
