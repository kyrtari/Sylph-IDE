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
  <p>信任后可以运行工程的构建脚本和手选工具。若已选择 clangd，打开 C/C++ 文件时会使用当前构建配置分析代码。未信任前仍可阅读和编辑文本。</p>
  <footer>
    <button class="secondary" onclick={() => void ws.resolveTrust(false)}>暂不信任</button>
    <button class="primary" onclick={() => void ws.resolveTrust(true)}>信任并继续</button>
  </footer>
</dialog>

<style>
  dialog { width: min(480px, 90vw); }
  .path { font-family: var(--mono); font-size: 12px; color: var(--text); }
  footer { display: flex; justify-content: flex-end; gap: 8px; margin-top: 18px; }
  button { padding: 5px 13px; }
</style>
