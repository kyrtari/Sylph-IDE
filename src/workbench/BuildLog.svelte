<script lang="ts">
  import { onMount } from "svelte";
  import type { Build } from "./build.svelte";

  let { build }: { build: Build } = $props();
  let dialog: HTMLDialogElement;
  let history = $state<number[]>([]);
  let busy = $state(false);
  onMount(() => dialog.showModal());

  async function move(back: boolean) {
    const current = build.fullLog;
    const offset = back ? history.at(-1) : current?.next;
    if (busy || !current || offset == null) return;
    busy = true;
    if (await build.readFullLog(offset)) {
      if (back) history.pop();
      else history.push(current.offset);
    }
    busy = false;
  }
</script>

<dialog bind:this={dialog} aria-label="完整构建日志" onclose={() => build.fullLog = null}>
  {#if build.fullLog}
    <header>
      <strong>完整构建日志</strong>
      <span>{build.fullLog.next ?? build.fullLog.size} / {build.fullLog.size} B</span>
      <button disabled={busy || !history.length} onclick={() => move(true)}>上一页</button>
      <button disabled={busy || build.fullLog.next == null} onclick={() => move(false)}>下一页</button>
      <button onclick={() => dialog.close()}>关闭</button>
    </header>
    {#key build.fullLog.offset}<pre>{build.fullLog.text}</pre>{/key}
  {/if}
</dialog>

<style>
  dialog[open] { margin: auto; width: min(920px, 92vw); height: min(640px, 82vh); padding: 0; box-shadow: var(--shadow-overlay-strong); display: flex; flex-direction: column; }
  header { display:flex; align-items:center; gap:12px; padding:8px 12px; background:var(--panel); border-bottom:1px solid var(--line); }
  header button { padding:4px 9px; }
  span { margin-left:auto; color:var(--muted); }
  button:hover { color: var(--accent); }
  pre { flex:1; overflow:auto; margin:0; padding:10px 12px; font:12px/1.5 var(--mono); user-select:text; white-space:pre-wrap; overflow-wrap:anywhere; }
</style>
