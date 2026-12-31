<script lang="ts">
  import { FileCode, FolderOpen } from "@lucide/svelte";
  import type { Workspace } from "./workspace.svelte";
  import { base } from "../services/workspace";
  import logo from "../../assets/sylph.png";
  import { files, sample } from "./sample";
  import type { Documents } from "./documents.svelte";
  import type { Layout } from "./layout.svelte";

  let { docs, layout, ws }: {
    ws: Workspace;
    docs: Documents;
    layout: Layout;
  } = $props();
</script>

<div class="welcome">
  <div class="content">
    <header>
      <img src={logo} alt="" width="44" height="44" />
      <div><h1>Sylph IDE</h1><span>Zephyr RTOS 开发环境</span></div>
    </header>
    <div class="columns">
      <section>
        <h2>开始</h2>
        {#if ws.desktop}<button onclick={()=>void ws.openProject()}><FolderOpen/>打开工程…<kbd>Ctrl+K Ctrl+O</kbd></button>{/if}
        {#if ws.project}
          <button onclick={()=>layout.showSide("files")}><FileCode/>{base(ws.project.root)}</button>
        {:else}
          <button onclick={() => docs.open(files[0])}><FileCode />打开示例 {sample}</button>
          <p>示例只在内存中编辑，不写入磁盘。</p>
        {/if}
      </section>
      <section>
        <h2>常用快捷键</h2>
        <div class="hint">快速打开文件<kbd>Ctrl+P</kbd></div>
        <div class="hint">搜索内容<kbd>Ctrl+Shift+F</kbd></div>
        <div class="hint">命令面板<kbd>Ctrl+Shift+P</kbd></div>
        {#if ws.desktop}<div class="hint">构建<kbd>Ctrl+Shift+B</kbd></div>{/if}
      </section>
    </div>
    {#if ws.recent.length}
      <section class="recent">
        <h2>最近工程</h2>
        {#each ws.recent as root}
          <button title={root} onclick={()=>ws.request(root)}><FolderOpen/>{base(root)}<small>{root}</small></button>
        {/each}
      </section>
    {/if}
  </div>
</div>

<style>
  .welcome { overflow: auto; flex: 1; container-type: inline-size; }
  .content { max-width: 760px; margin: 0 auto; padding: clamp(32px, 10vh, 96px) min(6cqw, 48px) 30px; }
  header { display: flex; align-items: center; gap: 14px; color: var(--muted); }
  h1, h2 { color: var(--text); font-weight: 500; margin: 0; }
  h1 { font-size: 27px; line-height: 1.25; }
  h2 { font-size: 17px; margin-bottom: 10px; }
  .columns { display: grid; grid-template-columns: 1fr 1fr; gap: 7%; margin-top: 36px; }
  .recent { margin-top:30px; }
  small { color:var(--muted); overflow:hidden; text-overflow:ellipsis; }
  button { width: 100%; height: 30px; gap: 8px; color: var(--accent); }
  button :global(svg) { width: 16px; height: 16px; }
  kbd { margin-left: auto; padding-right: 4px; }
  .hint { display:flex; align-items:center; height:30px; color:var(--soft); }
  p { font-size: 12px; color: var(--muted); margin: 0 0 5px 24px; }
  @container (max-width: 610px) {
    .columns { grid-template-columns: 1fr; gap: 24px; margin-top: 24px; }
  }
</style>
