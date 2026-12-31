<script lang="ts">
  import { tick } from "svelte";
  import {
    ChevronRight, Files, Folder, FolderOpen, Package,
    Search, Settings, Box, Wrench, Wind, FolderClosed,
  } from "@lucide/svelte";
  import { files, sample } from "./sample";
  import type { Documents } from "./documents.svelte";
  import type { Layout, SideView } from "./layout.svelte";
  import FileIcon from "./FileIcon.svelte";

  import FolderTree from "./Folder.svelte";
  import SearchView from "./SearchView.svelte";
  import type { Workspace } from "./workspace.svelte";

  let { layout, docs, ws }: {
    ws: Workspace;
    layout: Layout;
    docs: Documents;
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
  <button title="Zephyr 工作台" aria-pressed={layout.sidebar && layout.side === "zephyr"} onclick={() => select("zephyr")}><Wind /></button>
  <div class="spacer"></div>
  <button title="工作台设置 (Ctrl+,)" aria-label="工作台设置" aria-pressed={docs.active?.id === "settings"} onclick={() => docs.page("settings")}><Settings /></button>
</nav>

{#if layout.sidebar}
  <aside aria-label={names[layout.side]}>
    <header>
      {names[layout.side]}
      {#if ws.desktop && layout.side !== "search" && (ws.project || docs.active?.id !== "welcome")}
        <div class="tools">
          {#if ws.project}<button title="关闭工程 (Ctrl+K F)" onclick={()=>ws.request("")}><FolderClosed /></button>{/if}
          {#if docs.active?.id !== "welcome"}<button title="打开工程 (Ctrl+K Ctrl+O)" onclick={() => void ws.openProject()}><FolderOpen /></button>{/if}
        </div>
      {/if}
    </header>
    {#if layout.side === "search"}
      <SearchView {ws} {docs} bind:filters bind:this={view}/>
    {:else}
      <details open>
        <summary>{layout.side === "files" ? (ws.project ? "工程" : "内置示例") : "应用程序"}</summary>
        {#if ws.project}
          {#key ws.project.root}<FolderTree {ws} {docs} scope={ws.project}/>{/key}
        {:else}{@render tree()}{/if}
      </details>
      {#if layout.side === "zephyr"}
        <details open>
          <summary>工程配置</summary>
          <button class="row action" aria-current={docs.active?.id === "environment" ? "page" : undefined} onclick={() => docs.page("environment")}><Box size={16}/>Zephyr 环境</button>
          <button class="row action" aria-current={docs.active?.id === "build" ? "page" : undefined} onclick={() => docs.page("build")}><Wrench size={16}/>构建配置</button>
        </details>
      {/if}
      {#if ws.env.source}
        <details open>
          <summary>Zephyr 源码</summary>
          <button class="row action" onclick={()=>search(false,true)}><Search size={14}/>搜索源码</button>
          {#key ws.env.source.root}<FolderTree {ws} {docs} scope={ws.env.source}/>{/key}
        </details>
      {/if}
      {#if layout.side === "zephyr"}
        <details class="environment" open>
          <summary>当前环境</summary>
          <div class="row action muted" title={ws.env.checks.workspace?.path ?? ""}><Folder size={15} />West <small>{ws.env.checks.workspace?.path?.split(/[\\/]/).pop() ?? "未关联"}</small></div>
          <div class="row action muted" title={ws.env.checks.sdk?.path ?? ""}><Package size={15} />{ws.env.current?.name ?? "Zephyr SDK"} <small>{ws.env.checks.sdk?.path ? ws.env.checks.sdk.message : "未配置"}</small></div>
        </details>
      {/if}
    {/if}
  </aside>
{/if}

<style>
  nav { grid-area: 1/1/4/2; display: flex; flex-direction: column; align-items: stretch; background: var(--rail); color: var(--soft); border-right: 1px solid var(--line); }
  nav button { border-radius:0; height: 48px; justify-content: center; }
  nav button[aria-pressed="true"] { color: var(--accent); }
  nav button:nth-child(-n+3)[aria-pressed="true"] { box-shadow: var(--selection-rail-strong); }
  nav :global(svg) { width: 21px; height: 21px; }
  .spacer { flex: 1; }
  aside { grid-area: 1/2/4/3; display:flex; flex-direction:column; overflow: auto; background: var(--panel); border-right: 1px solid var(--line); }
  header { padding: 0 8px 0 16px; flex:none; height: 41px; font-weight:600; display: flex; align-items: center; font-size: 14px; }
  .environment { margin-top:auto; }
  details { border-top: 1px solid var(--line); }
  details[open] { padding-bottom: 16px; }
  summary { display: flex; align-items: center; cursor: pointer; font-size: 12px; font-weight: 600; height: 34px; gap: 9px; padding-left: 14px; }
  summary::before { content: ""; width: 6px; height: 6px; border: solid currentColor; border-width: 0 1px 1px 0; transform: rotate(-45deg); }
  details[open] summary::before { transform: translateY(-2px) rotate(45deg); }
  .row { display: flex; align-items: center; width: 100%; gap: 6px; padding: 0 9px; height: 28px; overflow:hidden; white-space: nowrap; }
  .row[aria-current="page"] { background: var(--selection); color: var(--accent); box-shadow: var(--selection-rail); border-radius:0; }
  .row.action { padding-left: 23px; }
  .nested { padding-left: 24px; }
  .file { padding-left: 44px; }
  .inside { padding-left: 60px; }
  .arrow { display: inline-flex; }
  .expanded { transform: rotate(90deg); }
  small { color: var(--muted); font-size: 12px; }
  .row small { margin-left: auto; overflow:hidden; text-overflow:ellipsis; }
</style>
