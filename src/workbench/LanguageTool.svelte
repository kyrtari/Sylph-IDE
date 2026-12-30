<script lang="ts">
  import type { Documents } from "./documents.svelte";
  import type { Intelligence } from "./intelligence.svelte";
  import { uriOf, hoverText, type Hover, type SymbolInfo } from "../services/language";
  let {docs,service,outline}:{docs:Documents;service:Intelligence;outline:boolean}=$props();
  type Row={name:string;line:number;column:number;depth:number};
  let rows=$state.raw<Row[]>([]);
  let message=$state("");
  let busy=$state(false);
  function flatten(symbols:SymbolInfo[],depth=0):Row[]{
    return symbols.flatMap(s=>{
      const pos=(s.selectionRange??s.range??s.location?.range)?.start;
      return pos?[{name:s.name,line:pos.line+1,column:pos.character+1,depth},...flatten(s.children??[],depth+1)]:[];
    });
  }
  $effect(()=>{
    const file=docs.current, client=service.client;
    rows=[];message="";
    if(!file || !service.supported(file)){message="打开工程中的 C/C++ 文件以查看。";return;}
    if(!client){message=service.status;return;}
  });
  // Keep the existing rows in place while typing. Only a new document or
  // language session should collapse the outline before the next response.
  $effect(()=>{
    const file=docs.current, client=service.client;
    busy=false;
    if(!client || !file || !service.supported(file))return;
    void docs.revision;
    busy=true;
    const position=outline?undefined:{line:docs.line-1,character:docs.column-1};
    let stale=false;
    const timer=setTimeout(async()=>{
      const textDocument={uri:uriOf(file)};
      if(!position){
        const symbols=await client.request<SymbolInfo[]>("textDocument/documentSymbol",{textDocument});
        if(stale)return;
        rows=flatten(symbols??[]);
        message=rows.length?"":"未找到符号";
      }else{
        const hover=await client.request<Hover>("textDocument/hover",{textDocument,position});
        if(!stale) message=hoverText(hover)||"将光标移到 API 名称上查看声明和说明。";
      }
      if(!stale)busy=false;
    },250);
    return ()=>{stale=true;clearTimeout(timer);};
  });
</script>

<div class="content" aria-busy={busy}>
  {#if message}<pre>{message}</pre>{/if}
  {#each rows as row}
    <button disabled={busy} style:padding-left={10+row.depth*12+"px"} onclick={()=>docs.current && docs.open(docs.current,row.line,false,row.column)}>
      <span>{row.name}</span><small>{row.line}</small>
    </button>
  {/each}
  {#if !outline && service.client && service.supported(docs.current)}
    <button class="action" onclick={()=>service.navigate()}>转到定义 <small>F12</small></button>
  {/if}
</div>

<style>
  .content {max-height:300px;overflow:auto;padding:5px 0;}
  button {display:flex;width:100%;align-items:center;justify-content:space-between;text-align:left;padding:4px 12px;font:12px var(--mono);}
  button:hover {background:var(--hover);}
  span {white-space:nowrap;overflow:hidden;text-overflow:ellipsis;}
  small {color:var(--muted);}
  pre {white-space:pre-wrap;overflow-wrap:anywhere;margin:6px 12px;font:12px/1.55 Consolas,monospace;color:var(--soft);}
  .action {color:var(--accent);}
</style>
