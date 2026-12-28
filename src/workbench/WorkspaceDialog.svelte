<script lang="ts">
  import { onMount, tick } from "svelte";
  import { disk } from "../services/workspace";
  import type { Workspace } from "./workspace.svelte";
  let {ws}:{ws:Workspace}=$props();
  const titles={project:"打开工程",file:"新建文件",folder:"新建文件夹",rename:"重命名",delete:"删除",copy:"另存为"};
  let dialog:HTMLDialogElement;
  let input:HTMLInputElement | undefined = $state();
  let value=$state("");
  let error=$state("");
  let busy=$state(false);
  onMount(()=>{
    value=ws.prompt?.value ?? "";
    dialog.showModal();
    void tick().then(()=>input?.select());
    return ()=>dialog?.close();
  });
  async function browse(){
    try { const path=await disk.pick(); if(path)value=path; }
    catch(e){error=String(e);}
  }
  async function submit(e:SubmitEvent) {
    e.preventDefault();
    if(busy)return;
    busy=true;
    try { await ws.submit(value); } catch(e){error=String(e);} finally{busy=false;}
  }
</script>
<dialog bind:this={dialog} aria-labelledby="file-title" oncancel={e=>{e.preventDefault();if(!busy)ws.cancel();}}>
  {#if ws.prompt}
    {const job=$derived(ws.prompt)}
    <form onsubmit={submit}>
      <h2 id="file-title">{titles[job.kind]}</h2>
      {#if job.kind==="delete"}
        <p>永久删除「{job.path}」？此操作无法撤销。仅支持文件和空目录。</p>
      {:else}
        {#if job.kind!=="project"}<p>{ws.project?.root} / {job.path}</p>{/if}
        <div>
          <input bind:this={input} aria-label={titles[job.kind]} bind:value required
            placeholder={job.kind==="project"?"输入已有工程目录的完整路径":job.kind==="copy"?"相对工程根目录的新路径":"名称"}/>
          {#if job.kind==="project"}<button type="button" onclick={browse}>浏览…</button>{/if}
        </div>
      {/if}
      {#if error}<p class="error" role="alert">{error}</p>{/if}
      <footer>
        <button type="button" disabled={busy} onclick={ws.cancel}>取消</button>
        <button class="primary" disabled={busy} type="submit">{job.kind==="project"?"打开":job.kind==="delete"?"确认删除":"确定"}</button>
      </footer>
    </form>
  {:else if ws.conflict}
    {const problem=$derived(ws.conflict)}
    <h2 id="file-title">无法保存 {problem.file.name}</h2>
    <p>{problem.reason}</p>
    <p>重新加载会丢弃当前修改。另存为会新建副本并保留原标签。</p>
    <footer>
      <button onclick={ws.cancel}>取消</button>
      <button onclick={()=>ws.reload(problem.file)}>重新加载</button>
      <button class="primary" onclick={()=>ws.ask("copy","",problem.file)}>另存为</button>
    </footer>
  {/if}
</dialog>
<style>
  dialog { width:min(490px,90vw); background:var(--canvas); color:var(--text); border:1px solid var(--line); padding:20px; box-shadow:0 5px 16px #0002; }
  dialog::backdrop {background:#15182040;}
  h2 {font-size:16px;margin:0 0 14px;overflow-wrap:anywhere;}
  p {overflow-wrap:anywhere;}
  div,footer {display:flex;gap:8px;}
  footer {justify-content:flex-end;margin-top:18px;}
  input {min-width:0;flex:1;padding:4px 7px;}
  button {background:var(--panel);padding:5px 13px;}
  .primary {background:var(--accent);color:var(--on-accent);}
  .primary:hover:not(:disabled) {background:var(--accent-hover);}
</style>
