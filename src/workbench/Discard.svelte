<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { Documents } from "./documents.svelte";
  import type { Workspace } from "./workspace.svelte";
  let { docs, ws }: { docs: Documents; ws: Workspace } = $props();
  const targets = $derived(docs.pending?.kind === "tab" ? [docs.pending.tab] : docs.unsaved);
  const writable = $derived(targets.every(t => t.kind === "file" && t.file.scope && !t.file.readonly));
  let saving = $state(false);
  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());

  function finish(discard: boolean) {
    // Resolve before another tab can receive a click in the next animation frame.
    dialog.close();
    docs.resolveClose(discard);
    if (!discard) void tick().then(() => docs.editor?.focus());
  }
  async function save() {
    saving = true;
    const done = await ws.saveAll(targets);
    saving = false;
    finish(done);
  }
</script>

<dialog bind:this={dialog} aria-labelledby="discard-title" oncancel={(event) => { event.preventDefault(); if (!saving) finish(false); }}>
  {#if docs.pending?.kind === "window"}
    <strong id="discard-title">退出前有 {docs.unsaved.length} 个文件尚未保存</strong>
    <p>{docs.unsaved.map(tab => tab.title).join("、")}</p>
  {:else if docs.pending?.kind === "switch"}
    <strong id="discard-title">切换或关闭工程前有未保存的修改</strong>
    <p>{docs.unsaved.map(tab => tab.title).join("、")}</p>
  {:else if docs.pending?.kind === "build"}
    <strong id="discard-title">构建前有 {docs.unsaved.length} 个文件尚未保存</strong>
    <p>{docs.unsaved.map(tab => tab.title).join("、")}</p>
  {:else if docs.pending?.kind === "tab"}
    <strong id="discard-title">{writable ? "关闭前保存 " + docs.pending.tab.title + " 的修改？" : "放弃 " + docs.pending.tab.title + " 的修改？"}</strong>
  {/if}
  <p>{writable ? "放弃后将丢失未保存的修改。" : "示例只在内存中编辑，关闭后修改将丢失。"}</p>
  <div>
    <button disabled={saving} onclick={() => finish(false)}>取消</button>
    {#if docs.pending?.kind === "build"}
      {#if writable}
        <button disabled={saving} onclick={save}>全部保存并构建</button>
      {:else}
        <button disabled={saving} onclick={() => finish(true)}>放弃修改并构建</button>
      {/if}
    {:else}
      <button disabled={saving} onclick={() => finish(true)}>{docs.pending?.kind === "window" ? "放弃并退出" : "放弃修改"}</button>
      {#if writable}<button disabled={saving} onclick={save}>{targets.length>1?"全部保存":"保存"}</button>{/if}
    {/if}
  </div>
</dialog>

<style>
  dialog { color: var(--text); background: var(--canvas); border: 1px solid var(--line); padding: 20px; }
  dialog::backdrop { background: #15182040; }
  p { color: var(--soft); overflow-wrap: anywhere; max-width: 420px; max-height: 25vh; overflow: auto; }
  div { display: flex; gap: 8px; justify-content: flex-end; }
  button { background: var(--panel); padding: 5px 14px; }
  button:last-child { color: var(--on-accent); background: var(--accent); }
  button:last-child:hover { background: var(--accent-hover); }
</style>
