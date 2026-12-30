<script lang="ts">
  import { inspect } from "../services/language";
  import type { ImageStats } from "../services/build";
  import type { Intelligence } from "./intelligence.svelte";
  let {service,tool}:{service:Intelligence;tool:"devicetree"|"kconfig"|"resources"}=$props();
  import { inspectLines, type Item } from "../services/insights";
  let lines=$state.raw<Item[]>([]);
  let stats=$state.raw<ImageStats>();
  let delta=$state.raw<{flash:number;ram:number}>();
  let query=$state("");
  let message=$state("");
  let limit=$state(80);
  let refresh=$state(0);
  const matches=$derived(lines.filter(row=>(row.text+" "+row.parent).toLowerCase().includes(query.trim().toLowerCase())));
  $effect(()=>{
    void refresh;
    const ctx=service.context;
    lines=[];stats=undefined;limit=80;
    if(!ctx){message=service.reason;return;}
    message="正在读取…";
    let stale=false;
    inspect<string|ImageStats>(ctx,tool).then(data=>{
      if(stale)return;
      message="";
      if(typeof data==="string") lines=inspectLines(data,tool==="kconfig");
      else {stats=data;delta=service.compare(ctx,data);}
    }).catch(e=>{if(!stale)message=String(e);});
    return ()=>{stale=true;};
  });
  function size(bytes:number){return (bytes/1024).toFixed(2)+" KiB";}
  function change(bytes:number){return (bytes>0?"+":"")+bytes+" B";}
</script>

<div class="content">
  <div class="bar">
    {#if tool!=="resources"}
      <input aria-label={tool==="kconfig"?"查询 Kconfig":"查询 Devicetree"} placeholder={tool==="kconfig"?"配置项或值":"节点、属性或别名"}
        bind:value={query} oninput={()=>limit=80}/>
    {:else}<span>ELF 占用估算</span>{/if}
    <button onclick={()=>refresh++}>刷新</button>
  </div>
  {#if message}<p>{message}</p>
  {:else if stats}
    {#if stats.flash_bytes!=null && stats.ram_bytes!=null}
      <div class="row"><b>Flash</b>{size(stats.flash_bytes)}</div>
      <div class="row"><b>RAM</b>{size(stats.ram_bytes)}</div>
      {#if delta}<p>与上次查看的不同镜像相比，Flash {change(delta.flash)}，RAM {change(delta.ram)}</p>{/if}
    {/if}
    {#each stats.sections as section}
      <div class="row" title={section.kind}><span>{section.name}</span>{section.size.toLocaleString()} B</div>
    {/each}
    {#each stats.notes as note}<p>{note}</p>{/each}
  {:else}
    <small>{tool==="kconfig"?".config":"zephyr.dts"} · {matches.length} 项</small>
    {#each matches.slice(0,limit) as row}
      <div class="item" title={row.parent}><small>{row.line}</small><code>{row.text}</code></div>
    {/each}
    {#if matches.length>limit}<button onclick={()=>limit+=80}>显示更多</button>{/if}
  {/if}
</div>

<style>
  .content {padding:6px 12px;max-height:300px;overflow:auto;font-size:12px;user-select:text;}
  .bar,.row,.item {display:flex;align-items:baseline;gap:8px;justify-content:space-between;margin-bottom:5px;}
  .bar {position:sticky;top:-6px;background:var(--panel);padding:4px 0;}
  .item {justify-content:start;margin:5px 0;}
  code,p,span {overflow-wrap:anywhere;min-width:0;}
  code {font:12px/1.5 Consolas,monospace;}
  .item small {width:30px;flex:none;text-align:right;}
  small,p {color:var(--muted);}
  input {width:0;flex:1;background:var(--canvas);border:1px solid var(--border);color:inherit;padding:4px;}
  button,b {color:var(--accent);}
</style>
