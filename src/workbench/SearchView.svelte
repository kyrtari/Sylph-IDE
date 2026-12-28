<script lang="ts">
  import { X } from "@lucide/svelte";
  import { disk, type Hit, type Matches, type Scope } from "../services/workspace";
  import { files, sample } from "./sample";
  import type { Documents } from "./documents.svelte";
  import type { Workspace } from "./workspace.svelte";
  let { docs, ws, filters = $bindable() }: { docs:Documents; ws:Workspace; filters:{query:string;source:boolean;names:boolean} } = $props();
  let input:HTMLInputElement;
  let data = $state.raw<Matches>({hits:[],skipped:0,truncated:false});
  let busy = $state(false);
  let message = $state("");
  let stop:()=>void = () => {};
  const scope = $derived(filters.source && ws.env.source ? ws.env.source : ws.project);
  const needle = $derived(filters.query.trim().toLowerCase());
  export function focus(){ input.select(); }
  function local(root:Scope|null,term:string,names:boolean) {
    const hits:Hit[]=[];
    const exclude:string[]=[];
    const candidates = root ? docs.tabs.flatMap(t=>t.kind==="file" && t.file.scope?.root===root.root && docs.modified(t) ? [t.file] : []) : files;
    for (const file of candidates) {
      const path=file.relative ?? file.path;
      if(names){
        if(!root && path.toLowerCase().includes(term)) hits.push({text:"",line:1,path});
      }else{
        exclude.push(path);
        const lines=docs.searchLines(file);
        for(let i=0;i<lines.length && hits.length<300;i++){
          if(lines[i].toLowerCase().includes(term)) hits.push({text:lines[i].trim().slice(0,280),line:i+1,path});
        }
      }
    }
    return {hits,exclude};
  }
  $effect(() => {
    const term=needle, root=scope, names=filters.names;
    void ws.revision;
    message=""; busy=false;
    data={hits:[],skipped:0,truncated:false};
    if (!term) return;
    if (!root?.source && !names) void docs.revision;
    let cancelled=false;
    busy=!!root;
    const timer=setTimeout(async ()=>{
      const {hits,exclude}=local(root,term,names);
      if(!root){data={hits,truncated:false,skipped:0};return;}
      try {
        const ticket=await disk.cancel();
        if(cancelled) return;
        data={hits,skipped:0,truncated:false};
        const result=await disk.search(root,ticket,names?term.replaceAll("\\","/"):term,names,exclude,batch=>{
          if (!cancelled && busy) data={...data,hits:[...data.hits,...batch].slice(0,300)};
        });
        if(!cancelled) data={...result,hits:[...hits,...result.hits].slice(0,300),truncated:result.truncated||hits.length+result.hits.length>300};
      }catch(e){if(!cancelled)message=String(e);}
      finally{if(!cancelled)busy=false;}
    },root?220:0);
    const cancel=()=>{
      cancelled=true; clearTimeout(timer);
      if(root)void disk.cancel().catch(()=>{});
    };
    stop=()=>{cancel();busy=false;message="已取消";};
    return cancel;
  });
  function open(hit:Hit,keep:boolean){
    if(scope)void ws.open(scope,hit.path,keep,filters.names?undefined:hit.line);
    else{
      const file=files.find(f=>f.path===hit.path);
      if(file)docs.open(file,filters.names?undefined:hit.line,!keep);
    }
  }
</script>

<div class="searchbox">
  <input aria-label={scope?"搜索目录":"搜索内置示例"} placeholder={filters.names?"输入文件名或相对路径":"搜索内容"} bind:value={filters.query} bind:this={input}
    onkeydown={e=>{if(e.key==="Escape" && busy)stop();}} />
  {#if filters.query}<button title="清空搜索" onclick={() => { filters.query=""; input.focus(); }}><X size={14}/></button>{/if}
</div>
<div class="filters">
  <select aria-label="搜索范围" value={scope?.source?"source":"project"} onchange={e=>filters.source=e.currentTarget.value==="source"}>
    <option value="project">{ws.project?"当前工程":sample}</option>
    {#if ws.env.source}<option value="source">Zephyr 源码</option>{/if}
  </select>
  <select aria-label="搜索方式" bind:value={filters.names}><option value={false}>内容</option><option value={true}>文件名</option></select>
</div>
<div class="summary" title={scope?.root}>
    {#if busy}搜索中… {data.hits.length || ""}<button onclick={()=>stop()}>取消</button>
  {:else if message}{message}
  {:else if needle}{data.hits.length} 个匹配项{data.truncated?" · 仅前 300 项":""}{data.skipped?" · 跳过 "+data.skipped+" 项":""}
  {:else}{scope?.root ?? sample}{/if}
</div>
{#each data.hits as hit}
  <button class="result" title={hit.path} onclick={e=>open(hit,e.detail!==1)}>
    <small>{hit.path}{filters.names?"":" · "+hit.line}</small>
    {#if hit.text}<span>{hit.text}</span>{/if}
  </button>
{/each}
<style>
  .searchbox {display:flex;margin:3px 10px 8px;position:relative;}
  input {flex:1;min-width:0;padding:4px 24px 4px 6px;}
  .searchbox button {position:absolute;right:3px;top:3px;padding:3px;}
  .filters,.summary {display:flex;gap:6px;margin:7px 10px;font-size:12px;}
  select {flex:1;min-width:0;padding:3px;}
  .summary {color:var(--muted);overflow-wrap:anywhere;}
  .summary button {color:var(--accent);}
  .result {display:grid;width:100%;text-align:left;gap:2px;padding:5px 12px;}
  .result small,.result span {overflow:hidden;text-overflow:ellipsis;white-space:nowrap;}
  .result small {color:var(--muted);font-size:12px;}
  .result span {font:12px/1.6 var(--mono);}
</style>
