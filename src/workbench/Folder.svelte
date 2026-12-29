<script lang="ts">
  import { ChevronRight, FilePlus, Folder, FolderOpen, FolderPlus, Pencil, RefreshCw, Trash2 } from "@lucide/svelte";
  import Branch from "./Folder.svelte";
  import { base, disk, join, key, type Entry, type Scope } from "../services/workspace";
  import type { Workspace } from "./workspace.svelte";
  import type { Documents } from "./documents.svelte";
  import FileIcon from "./FileIcon.svelte";
  let { ws, docs, scope, path="", depth=0 }: {
    ws:Workspace; docs:Documents; scope:Scope; path?:string; depth?:number;
  } = $props();
  let expanded = $state(false);
  let entries = $state.raw<Entry[]>([]);
  let error = $state("");
  let loading = $state(false);
  $effect(() => {
    if (!path && !scope.source) expanded = true;
  });
  $effect(() => {
    if (!expanded) return;
    void ws.revision;
    let live=true;
    error="";
    loading=true;
    void disk.list(scope,path).then(items => {
      if (live) entries=items;
    }).catch(reason => { if(live) { error=String(reason); entries=[]; } })
      .finally(() => { if (live) loading=false; });
    return () => {live=false;};
  });
  function action(e:KeyboardEvent,relative:string) {
    if(scope.source || !relative) return;
    if(e.key==="F2" || e.key==="Delete") {
      e.preventDefault(); ws.ask(e.key==="F2"?"rename":"delete",relative);
    }
  }
</script>

{#snippet actions(relative:string,dir:boolean)}
  {#if !scope.source || !relative}
    <div class="ops tools">
      {#if dir && !scope.source}
        <button title="新建文件" onclick={() => {expanded=true;ws.ask("file",relative);}}><FilePlus/></button>
        <button title="新建文件夹" onclick={() => {expanded=true;ws.ask("folder",relative);}}><FolderPlus/></button>
      {/if}
      {#if relative && !scope.source}
        <button title="重命名 (F2)" onclick={() => ws.ask("rename",relative)}><Pencil/></button>
        <button title="删除 (Delete)" onclick={() => ws.ask("delete",relative)}><Trash2/></button>
      {:else if !relative}
        <button title="刷新目录" onclick={ws.refresh}><RefreshCw/></button>
      {/if}
    </div>
  {/if}
{/snippet}

<div class="entry" style:padding-left={7+depth*14+"px"}>
  <button class="item" aria-expanded={expanded} title={join(scope.root,path)}
    onkeydown={e=>action(e,path)} onclick={()=>expanded=!expanded}>
    <span class={{open:expanded}}><ChevronRight size={13}/></span>
    {#if expanded}<FolderOpen size={15} color="var(--folder)"/>{:else}<Folder size={15} color="var(--folder)"/>{/if}
    <span class="name">{base(path || scope.root)}</span>
    {#if scope.source && !path}<small>只读</small>{/if}
  </button>
  {@render actions(path,true)}
</div>
{#if expanded}
  {#if error}<p class="error">{error}</p>
  {:else if loading && !entries.length}<p>正在读取…</p>
  {:else if !entries.length}<p>空目录</p>{/if}
  {#each entries as entry (entry.name)}
    {const relative = $derived(join(path,entry.name))}
    {#if entry.dir}
      <Branch {ws} {docs} {scope} path={relative} depth={depth+1}/>
    {:else}
      <div class={["entry", {current:docs.current?.path===key(scope,relative)}]} style:padding-left={39+depth*14+"px"}>
        <button class="item file" title={join(scope.root,relative)} onkeydown={e=>action(e,relative)}
          onclick={e=>ws.open(scope,relative,e.detail!==1)}>
          <FileIcon name={entry.name}/><span class="name">{entry.name}</span>
        </button>
        {@render actions(relative,false)}
      </div>
    {/if}
  {/each}
{/if}

<style>
  .entry { display:flex; align-items:center; min-height:28px; position:relative; }
  .entry:hover, .entry:hover button { background:var(--hover); }
  .entry.current, .entry.current:not(:hover) button { background:var(--selection); }
  .entry.current { box-shadow: inset 2px 0 var(--accent); color:var(--accent); }
  .ops { display:none; padding:0 3px; }
  .ops button { padding:4px; }
  .entry:hover .ops,.entry:focus-within .ops {display:flex;}
  .item { gap:7px; min-width:0; height:28px; flex:1; }
  .item span:first-child {display:flex;}
  .open {transform:rotate(90deg);}
  .name { text-overflow:ellipsis; overflow:hidden; }
  small {margin-left:auto; padding-right:8px; color:var(--muted);}
  p {font-size:12px; padding:0 16px; margin:4px 0; color:var(--muted);overflow-wrap:anywhere;}
</style>
