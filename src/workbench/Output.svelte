<script lang="ts" module>
  export type Entry = { time: string; message: string; error: boolean };
</script>

<script lang="ts">
  import { tick } from "svelte";
  import { RefreshCw, Trash2, X } from "@lucide/svelte";

  let { entries, pending, refresh, clear, close }: {
    entries: Entry[];
    pending: boolean;
    refresh: () => void;
    clear: () => void;
    close: () => void;
  } = $props();

  let log: HTMLDivElement;
  $effect(() => {
    if (entries.length) {
      void tick().then(() => log?.scrollTo(0, log.scrollHeight));
    }
  });
</script>

<section aria-label="输出面板">
  <header>
    <strong>输出</strong>
    <span>工作台</span>
    <div class="tools">
      <button title="重新读取 Rust 版本" disabled={pending} onclick={refresh}><RefreshCw /></button>
      <button title="清空输出" disabled={!entries.length} onclick={clear}><Trash2 /></button>
      <button title="关闭输出面板 (Ctrl+J)" onclick={close}><X /></button>
    </div>
  </header>
  <div class="log" bind:this={log} role="log" aria-label="工作台消息">
    {#each entries as entry}
      <div class={["line", { error: entry.error }]}>
        <time>{entry.time}</time>
        <span>{entry.message}</span>
      </div>
    {:else}
      <span class="muted">暂无输出</span>
    {/each}
  </div>
</section>

<style>
  section { grid-area: 3/1; display: grid; grid-template-rows: 31px minmax(0, 1fr); min-height: 0; border-top: 1px solid var(--line); }
  header { display: flex; gap: 14px; align-items: center; padding: 0 3px 0 15px; border-bottom: 1px solid var(--line); color: var(--muted); font-size: 12px; }
  strong { line-height: 28px; color: var(--text); border-bottom: 2px solid var(--accent); font-weight: 500; }
  .log { overflow: auto; padding: 7px 15px; font: 13px/1.6 var(--mono); user-select: text; }
  .line { display: flex; gap: 16px; overflow-wrap: anywhere; }
  time { color: var(--muted); }
</style>
