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
  const intelligence = $derived(ws.intelligence);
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
        open:()=>{if (ws.desktop) void ws.openProject();},
        close:()=>{if(ws.project)ws.request("");},
        save:()=>{void ws.saveAll();},
        navigate:references=>void intelligence.navigate(references),
        breakpoint:line=>ws.debug.toggle(line),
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
      simple = editor.show(current, target, request?.column);
    });
  });
  $effect(() => adapter?.configure(prefs.values, !!simple));
  $effect(()=>{
    // Retain one catalog through tab changes, never share it with a bundled sample.
    const context=!file || file.scope ? intelligence.context : undefined;
    adapter?.activateBuild(context,!simple && !file?.readonly ? file?.mode : undefined);
  });
  $effect(() => {
    if (file) adapter?.mark(ws.debug.markers,ws.debug.execution);
  });
  $effect(()=>{
    const editor=adapter, client=intelligence.client;
    if (!editor || !client) return;
    let live=true;
    void import("./semantic").then(({bindSemantic})=>{
      if (live) editor.bind(bindSemantic(client),intelligence.supported);
    }).catch(e=>{if(live) error=String(e);});
    return ()=>{live=false;editor.bind();};
  });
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
      {#if !simple && intelligence.supported(file) && intelligence.context?.input.clangd}
        <small class="language" title={intelligence.status}>{intelligence.client?"clangd":intelligence.status}</small>
      {/if}
    </div>
  {/if}
  {#if intelligence.results}
    <div class="locations">
      <button class="close" onclick={intelligence.dismiss}>关闭</button>
      <b>{intelligence.results.title}</b>
      {#each intelligence.results.targets as target}
        <button onclick={()=>intelligence.jump(target)}>{target.path} · {target.line}:{target.column}</button>
      {/each}
    </div>
  {/if}
  {#if error}<p class="error" role="alert">编辑器加载失败，关闭示例后可重试。{error}</p>
  {:else if !adapter}<p role="status">正在加载编辑器…</p>{/if}
  <div class="surface" bind:this={host}></div>
</div>

<style>
  .pane:not([hidden]) { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .surface { min-height: 0; flex: 1; overflow: hidden; }
  .surface :global(.sylph-breakpoint), .surface :global(.sylph-bound) {
    cursor:pointer;
    background:radial-gradient(circle,transparent 3px,var(--editor-breakpoint) 3px 5px,transparent 5px);
  }
  .surface :global(.sylph-bound) {background:radial-gradient(circle,var(--editor-breakpoint) 5px,transparent 5px);}
  .surface :global(.sylph-execution) {background:var(--editor-execution-bg);box-shadow:inset 3px 0 var(--editor-execution-rail);}
  .language { margin-left:auto;overflow:hidden;text-overflow:ellipsis; }
  .locations { padding:6px 12px; font-size:12px; max-height:35%; overflow:auto; background:var(--panel); border-bottom:1px solid var(--line); }
  .locations button {display:block; padding:4px 0; color:var(--accent); text-align:left; overflow-wrap:anywhere;}
  .locations button:hover {text-decoration:underline;}
  .close {float:right;}
  .crumbs { display: flex; align-items: center; gap: 5px; padding: 0 12px 0 16px; height: 32px; border-bottom: 1px solid var(--line); flex: none; color: var(--muted); font-size: 12px; white-space: nowrap; overflow: hidden; }
  .crumbs span { margin-left: auto; }
  b { font-weight: 400; }
  small { color: var(--accent); font-size: 12px; margin-left: 6px; }
  p { margin: 14px; overflow-wrap: anywhere; }
</style>
