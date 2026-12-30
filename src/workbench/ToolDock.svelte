<script lang="ts">
  import { tick } from "svelte";
  import { ChevronRight, Settings2, X } from "@lucide/svelte";
  import { tools, type ToolState } from "./tools.svelte";

  import type { Documents } from "./documents.svelte";
  import type { Intelligence } from "./intelligence.svelte";
  import LanguageTool from "./LanguageTool.svelte";
  import BuildTool from "./BuildTool.svelte";
  let { state, close, docs, service }: { state: ToolState; close: () => void; docs:Documents; service:Intelligence } = $props();
  let body: HTMLDivElement;

  function manage() {
    state.manage();
    void tick().then(() => {
      body?.scrollTo(0, 0);
      body?.querySelector<HTMLElement>(state.editing ? "input" : ".title")?.focus();
    });
  }
</script>

<aside aria-label="开发辅助工具">
  <header class="tabbar">
    <strong>开发辅助工具</strong>
    <div class="tools">
      <button title="选择工具" aria-label="选择工具" aria-expanded={state.editing}
        disabled={!state.selected.length} onclick={manage}><Settings2 /></button>
      <button title="关闭右侧栏 (Ctrl+Alt+B)" onclick={close}><X /></button>
    </div>
  </header>
  <div class="body" bind:this={body}>
    {#if state.editing}
      <fieldset>
        <legend>选择要显示的工具</legend>
        {#each tools as tool}
          <label>
            <input type="checkbox" checked={state.selected.includes(tool.id)}
              onchange={(e) => state.select(tool.id, e.currentTarget.checked)} />
            <tool.icon size={15} />{tool.title}
          </label>
        {/each}
        <div class="note">
          <span>折叠面板可暂停查询。</span>
          {#if state.selected.length}
            <button onclick={manage}>完成</button>
          {/if}
        </div>
      </fieldset>
    {/if}
    {#if !state.persisted}<p class="error">无法写入本机，选择仅在本次有效。</p>{/if}
    {#each tools as tool (tool.id)}
      {#if state.selected.includes(tool.id)}
        {const expanded = $derived(!state.collapsed.includes(tool.id))}
        <section id={"tool-" + tool.id}>
          <button class="title" aria-expanded={expanded} onclick={() => state.toggle(tool.id)}>
            <span class={{ expanded }}><ChevronRight size={14} /></span>
            <tool.icon size={15} />{tool.title}
          </button>
          {#if expanded}
            {#if tool.id==="outline" || tool.id==="api"}
              <LanguageTool {docs} {service} outline={tool.id==="outline"}/>
            {:else}
              <BuildTool {service} tool={tool.id}/>
            {/if}
          {/if}
        </section>
      {/if}
    {/each}
  </div>
</aside>

<style>
  aside { grid-area: 1/6/4/7; background: var(--panel); display: flex; flex-direction: column; border-left: 1px solid var(--line); min-height: 0; }
  header { align-items: center; padding-left: 12px; }
  strong { font-weight: 500; }
  .body { overflow: auto; }
  fieldset { margin: 12px 0 0; padding: 6px 12px 12px; border: 0; min-width: 0; }
  legend, .note, p { font-size: 12px; color: var(--muted); }
  label, .title { display: flex; align-items: center; gap: 8px; height: 28px; cursor: pointer; }
  label:hover { background: var(--hover); }
  input { accent-color: var(--accent); }
  .note { display: flex; gap: 8px; justify-content: space-between; align-items: center; margin-top: 10px; }
  .note button { padding: 3px 10px; background: var(--accent); color: var(--on-accent); }
  .note button:hover { background: var(--accent-hover); }
  .title { width: 100%; padding-left: 6px; background: var(--panel); border-top: 1px solid var(--line); font-weight: 600; }
  .title span { display: flex; }
  .expanded { transform: rotate(90deg); }
  p { margin: 10px 16px 16px 28px; line-height: 1.7; }
</style>
