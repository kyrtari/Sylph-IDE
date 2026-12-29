<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { ChevronRight } from "@lucide/svelte";
  import { sample } from "../workbench/sample";
  import FileIcon from "../workbench/FileIcon.svelte";
  import type { Documents } from "../workbench/documents.svelte";
  import type { Preferences } from "../workbench/preferences.svelte";
  import type { mountEditor } from "./monaco";

  import type { Workspace } from "../workbench/workspace.svelte";
  let { docs, prefs, focusMode, ws }: {
    ws: Workspace;
    docs: Documents;
    prefs: Preferences;
    focusMode: () => void;
  } = $props();
  const file = $derived(docs.current);
  let host: HTMLDivElement;
  let adapter = $state.raw<ReturnType<typeof mountEditor>>();
  let error = $state("");
  let simple = $state<string>();
  let consumed: Documents["jump"];

  onMount(() => {
    let alive = true;
    void import("./monaco").then(({ mountEditor }) => {
      if (!alive) return;
      adapter = mountEditor(host, docs, focusMode, {
        open:()=>{if (ws.desktop) ws.ask("project");},
        close:()=>{if(ws.project)ws.request("");},
        save:()=>{void ws.saveAll();},
      });
      docs.attach(adapter);
    }).catch(reason => { error = String(reason); });
    return () => {
      alive = false;
      docs.attach();
      adapter?.dispose();
    };
  });

  $effect(() => {
    const editor = adapter;
    const current = file;
    const request = docs.jump;
    if (!editor) return;
    untrack(() => {
      const target = request && request.file === current && consumed !== request ? request.line : undefined;
      consumed = request;
      simple = editor.show(current, target);
    });
  });
  $effect(() => adapter?.configure(prefs.values, !!simple));
  $effect(() => {
    const open = docs.tabs.flatMap(tab => tab.kind === "file" ? [tab.file] : []);
    const editor = adapter;
    untrack(() => editor?.retain(open));
  });
</script>

<div class="pane" hidden={!file}>
  {#if file}
    <div class="crumbs">
      {#if file.scope}
        <b title={file.scope.root}>{file.scope.root.split(/[\\/]/).pop()}</b>
      {:else}{sample}{/if}
      {#each (file.relative ?? file.path).split("/").slice(0,-1) as segment}
        <ChevronRight size={13} />{segment}
      {/each}
      <ChevronRight size={13} /><FileIcon name={file.name} />{file.name}
      {#if simple}
        <small title={simple + "。暂停语法高亮、折叠和自动换行，仍可编辑。"}>简化模式</small>
      {/if}
      {#if file.readonly}<span title={file.scope?.root}>{file.readonly}</span>
      {:else if !file.scope}<span title="更改只在此标签内保留，关闭后重置">内存副本</span>{/if}
    </div>
  {/if}
  {#if error}<p class="error" role="alert">编辑器加载失败，关闭示例后可重试。{error}</p>
  {:else if !adapter}<p role="status">正在加载编辑器…</p>{/if}
  <div class="surface" bind:this={host}></div>
</div>

<style>
  .pane:not([hidden]) { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .surface { min-height: 0; flex: 1; overflow: hidden; }
  .crumbs { display: flex; align-items: center; gap: 5px; padding: 0 12px 0 16px; height: 32px; border-bottom: 1px solid var(--line); flex: none; color: var(--muted); font-size: 12px; white-space: nowrap; overflow: hidden; }
  .crumbs span { margin-left: auto; }
  b { font-weight: 400; }
  small { color: var(--accent); font-size: 12px; margin-left: 6px; }
  p { margin: 14px; overflow-wrap: anywhere; }
</style>
