<script lang="ts">
  import { onMount } from "svelte";
  import type { Workspace } from "./workspace.svelte";
  let { ws }: { ws: Workspace } = $props();
  let dialog: HTMLDialogElement;
  onMount(() => {
    dialog.showModal();
    return () => dialog?.close();
  });
</script>

<dialog bind:this={dialog} aria-labelledby="trust-title"
  oncancel={(event) => { event.preventDefault(); void ws.resolveTrust(false); }}>
  <h2 id="trust-title">信任此工程并运行外部工具？</h2>
  <p class="path">{ws.project?.root}</p>
  <p>Sylph 将只调用你在「Zephyr 环境」中手选的工具进行探测与构建，不修改系统环境，也不会向工程写入 IDE 配置。未信任前仍可阅读和编辑文本。</p>
  <footer>
    <button onclick={() => void ws.resolveTrust(false)}>暂不信任</button>
    <button class="primary" onclick={() => void ws.resolveTrust(true)}>信任并继续</button>
  </footer>
</dialog>

<style>
  dialog { width: min(480px, 90vw); color: var(--text); background: var(--canvas); border: 1px solid var(--line); padding: 20px; box-shadow: 0 5px 16px #0002; }
  dialog::backdrop { background: #15182040; }
  h2 { font-size: 16px; margin: 0 0 12px; }
  p { margin: 8px 0; color: var(--soft); line-height: 1.6; overflow-wrap: anywhere; }
  .path { font-family: var(--mono); font-size: 12px; color: var(--text); }
  footer { display: flex; justify-content: flex-end; gap: 8px; margin-top: 18px; }
  button { background: var(--panel); border: 1px solid var(--line); padding: 5px 13px; }
  .primary { background: var(--accent); color: var(--on-accent); border-color: transparent; }
  .primary:hover:not(:disabled) { background: var(--accent-hover); }
</style>
